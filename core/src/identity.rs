use crate::auth::AuthenticatedUser;
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

const SCHEMA_VERSION: u32 = 1;
const MAX_FILE_BYTES: u64 = 256 * 1024;
const MAX_ACCOUNTS: usize = 256;
const MIN_PASSWORD_BYTES: usize = 12;
const MAX_PASSWORD_BYTES: usize = 128;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Account {
    user_id: String,
    password_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IdentityFile {
    schema_version: u32,
    revision: u64,
    accounts: Vec<Account>,
}

impl Default for IdentityFile {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            revision: 0,
            accounts: Vec::new(),
        }
    }
}

impl IdentityFile {
    fn validate(&self) -> Result<(), IdentityError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(IdentityError::UnsupportedVersion);
        }
        if self.accounts.len() > MAX_ACCOUNTS {
            return Err(IdentityError::InvalidStore);
        }

        let mut names = HashSet::with_capacity(self.accounts.len());
        for account in &self.accounts {
            if !valid_user_id(&account.user_id)
                || !names.insert(account.user_id.as_str())
                || account.password_hash.len() > 256
                || !PasswordHash::new(&account.password_hash)
                    .is_ok_and(|hash| hash.algorithm.as_str() == "argon2id")
            {
                return Err(IdentityError::InvalidStore);
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum IdentityError {
    Io(io::Error),
    Json(serde_json::Error),
    UnsupportedVersion,
    InvalidStore,
    InvalidUserId,
    InvalidPassword,
    AlreadyExists,
    CapacityReached,
    RandomUnavailable,
    Unavailable,
}

impl std::fmt::Display for IdentityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::Io(error) => return write!(f, "identity store I/O error: {error}"),
            Self::Json(error) => return write!(f, "invalid identity store JSON: {error}"),
            Self::UnsupportedVersion => "unsupported identity store schema",
            Self::InvalidStore => "identity store is invalid",
            Self::InvalidUserId => {
                "user id must be 3-32 lowercase ASCII letters, digits, '_' or '-'"
            },
            Self::InvalidPassword => "password must be 12-128 bytes",
            Self::AlreadyExists => "user id already exists",
            Self::CapacityReached => "identity store capacity reached",
            Self::RandomUnavailable => "secure random source unavailable",
            Self::Unavailable => "identity store lock unavailable",
        };
        f.write_str(message)
    }
}

impl std::error::Error for IdentityError {}

impl From<io::Error> for IdentityError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for IdentityError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Persistent local identities. Enrollment is an internal library operation;
/// this store does not expose an HTTP registration endpoint.
pub struct IdentityStore {
    directory: PathBuf,
    data: Mutex<IdentityFile>,
}

impl IdentityStore {
    pub fn open(directory: impl AsRef<Path>) -> Result<Self, IdentityError> {
        let directory = directory.as_ref().to_path_buf();
        fs::create_dir_all(&directory)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))?;
        }

        let store = Self {
            directory,
            data: Mutex::new(IdentityFile::default()),
        };
        let data = store.load_or_initialize()?;
        *store.data.lock().map_err(|_| IdentityError::Unavailable)? = data;
        Ok(store)
    }

    /// Creates a local account. Callers must enforce owner-controlled
    /// bootstrap or invitation policy before invoking this method.
    pub fn enroll(&self, user_id: &str, password: &str) -> Result<(), IdentityError> {
        if !valid_user_id(user_id) {
            return Err(IdentityError::InvalidUserId);
        }
        if !(MIN_PASSWORD_BYTES..=MAX_PASSWORD_BYTES).contains(&password.len()) {
            return Err(IdentityError::InvalidPassword);
        }

        let salt = random_salt()?;
        let password_hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| IdentityError::InvalidPassword)?
            .to_string();

        let mut data = self.data.lock().map_err(|_| IdentityError::Unavailable)?;
        if data
            .accounts
            .iter()
            .any(|account| account.user_id == user_id)
        {
            return Err(IdentityError::AlreadyExists);
        }
        if data.accounts.len() >= MAX_ACCOUNTS {
            return Err(IdentityError::CapacityReached);
        }

        let mut updated = data.clone();
        updated.accounts.push(Account {
            user_id: user_id.to_owned(),
            password_hash,
        });
        updated.revision = updated.revision.saturating_add(1);
        updated.validate()?;
        self.save(&updated)?;
        *data = updated;
        Ok(())
    }

    /// Returns no identity for either an unknown user or an incorrect password.
    pub fn verify(&self, user_id: &str, password: &str) -> Option<AuthenticatedUser> {
        if !valid_user_id(user_id) || password.len() > MAX_PASSWORD_BYTES {
            return None;
        }

        let data = self.data.lock().ok()?;
        let account = data
            .accounts
            .iter()
            .find(|account| account.user_id == user_id)?;
        let parsed = PasswordHash::new(&account.password_hash).ok()?;
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .ok()?;
        Some(AuthenticatedUser {
            user_id: account.user_id.clone(),
        })
    }

    pub fn account_count(&self) -> Result<usize, IdentityError> {
        self.data
            .lock()
            .map(|data| data.accounts.len())
            .map_err(|_| IdentityError::Unavailable)
    }

    fn load_or_initialize(&self) -> Result<IdentityFile, IdentityError> {
        let path = self.file_path();
        match fs::symlink_metadata(&path) {
            Ok(metadata) => {
                if !metadata.file_type().is_file() || metadata.len() > MAX_FILE_BYTES {
                    return Err(IdentityError::InvalidStore);
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
                }
                let mut contents = String::new();
                File::open(path)?
                    .take(MAX_FILE_BYTES + 1)
                    .read_to_string(&mut contents)?;
                if contents.len() as u64 > MAX_FILE_BYTES {
                    return Err(IdentityError::InvalidStore);
                }
                let data: IdentityFile = serde_json::from_str(&contents)?;
                data.validate()?;
                Ok(data)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let data = IdentityFile::default();
                self.save(&data)?;
                Ok(data)
            }
            Err(error) => Err(IdentityError::Io(error)),
        }
    }

    fn save(&self, data: &IdentityFile) -> Result<(), IdentityError> {
        let contents = serde_json::to_vec_pretty(data)?;
        if contents.len() as u64 > MAX_FILE_BYTES {
            return Err(IdentityError::InvalidStore);
        }

        let temporary = self
            .directory
            .join(format!(".accounts.json.tmp-{}", std::process::id()));
        let result = (|| -> Result<(), IdentityError> {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&temporary)?;
            file.write_all(&contents)?;
            file.write_all(b"\n")?;
            file.sync_all()?;
            fs::rename(&temporary, self.file_path())?;
            File::open(&self.directory)?.sync_all()?;
            Ok(())
        })();

        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }

    fn file_path(&self) -> PathBuf {
        self.directory.join("accounts.json")
    }
}

fn valid_user_id(value: &str) -> bool {
    (3..=32).contains(&value.len())
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
        })
}

fn random_salt() -> Result<SaltString, IdentityError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| IdentityError::RandomUnavailable)?;
    SaltString::encode_b64(&bytes).map_err(|_| IdentityError::RandomUnavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("vernux-identity-test-{}-{id}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn enrolls_verifies_and_persists_account() {
        let directory = TestDirectory::new();
        let store = IdentityStore::open(&directory.0).unwrap();
        store
            .enroll("local_owner", "correct horse battery")
            .unwrap();

        assert_eq!(store.account_count().unwrap(), 1);
        assert_eq!(
            store.verify("local_owner", "correct horse battery"),
            Some(AuthenticatedUser {
                user_id: "local_owner".to_owned()
            })
        );
        assert_eq!(store.verify("local_owner", "incorrect password"), None);
        assert_eq!(store.verify("unknown_user", "correct horse battery"), None);

        let reopened = IdentityStore::open(&directory.0).unwrap();
        assert_eq!(
            reopened.verify("local_owner", "correct horse battery"),
            Some(AuthenticatedUser {
                user_id: "local_owner".to_owned()
            })
        );
    }

    #[test]
    fn rejects_duplicate_names_and_invalid_credentials() {
        let directory = TestDirectory::new();
        let store = IdentityStore::open(&directory.0).unwrap();

        assert!(matches!(
            store.enroll("ab", "correct horse battery"),
            Err(IdentityError::InvalidUserId)
        ));
        assert!(matches!(
            store.enroll("owner", "short"),
            Err(IdentityError::InvalidPassword)
        ));

        store.enroll("owner", "correct horse battery").unwrap();
        assert!(matches!(
            store.enroll("owner", "another correct password"),
            Err(IdentityError::AlreadyExists)
        ));
    }

    #[test]
    fn rejects_unknown_schema_without_resetting_store() {
        let directory = TestDirectory::new();
        fs::create_dir_all(&directory.0).unwrap();
        fs::write(
            directory.0.join("accounts.json"),
            r#"{"schema_version":99,"revision":0,"accounts":[]}"#,
        )
        .unwrap();
        assert!(matches!(
            IdentityStore::open(&directory.0),
            Err(IdentityError::UnsupportedVersion)
        ));
    }
}
