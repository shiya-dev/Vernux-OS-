use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const SCHEMA_VERSION: u32 = 1;
const MAX_STATE_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub theme: Theme,
    pub locale: String,
    pub reduce_motion: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            locale: "en-US".to_owned(),
            reduce_motion: false,
        }
    }
}

impl Preferences {
    fn validate(&self) -> Result<(), StateError> {
        let valid_locale = !self.locale.is_empty()
            && self.locale.len() <= 35
            && self
                .locale
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !valid_locale {
            return Err(StateError::Invalid(
                "locale must be a 1-35 character ASCII language tag",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SystemConfig {
    pub schema_version: u32,
    pub revision: u64,
    pub preferences: Preferences,
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            revision: 0,
            preferences: Preferences::default(),
        }
    }
}

impl SystemConfig {
    fn validate(&self) -> Result<(), StateError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(StateError::UnsupportedVersion(self.schema_version));
        }
        self.preferences.validate()
    }
}

#[derive(Debug)]
pub enum StateError {
    Io(io::Error),
    Json(serde_json::Error),
    UnsupportedVersion(u32),
    Invalid(&'static str),
}

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "state I/O error: {error}"),
            Self::Json(error) => write!(f, "invalid state JSON: {error}"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported state schema version: {version}")
            }
            Self::Invalid(message) => write!(f, "invalid system state: {message}"),
        }
    }
}

impl std::error::Error for StateError {}

impl From<io::Error> for StateError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for StateError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Stores non-secret system preferences in one bounded, versioned JSON file.
/// Writes use a same-directory temporary file and atomic rename.
pub struct StateStore {
    directory: PathBuf,
}

impl StateStore {
    pub fn open(directory: impl AsRef<Path>) -> Result<Self, StateError> {
        let directory = directory.as_ref().to_path_buf();
        fs::create_dir_all(&directory)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))?;
        }
        Ok(Self { directory })
    }

    pub fn load_or_initialize(&self) -> Result<SystemConfig, StateError> {
        let path = self.state_path();
        match fs::symlink_metadata(&path) {
            Ok(metadata) => {
                if !metadata.file_type().is_file() {
                    return Err(StateError::Invalid("state path is not a regular file"));
                }
                if metadata.len() > MAX_STATE_BYTES {
                    return Err(StateError::Invalid("state file exceeds 64 KiB"));
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
                }
                let file = File::open(path)?;
                let mut contents = String::with_capacity(metadata.len() as usize);
                file.take(MAX_STATE_BYTES + 1)
                    .read_to_string(&mut contents)?;
                if contents.len() as u64 > MAX_STATE_BYTES {
                    return Err(StateError::Invalid("state file exceeds 64 KiB"));
                }
                let config: SystemConfig = serde_json::from_str(&contents)?;
                config.validate()?;
                Ok(config)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let config = SystemConfig::default();
                self.save(&config)?;
                Ok(config)
            }
            Err(error) => Err(StateError::Io(error)),
        }
    }

    pub fn save(&self, config: &SystemConfig) -> Result<(), StateError> {
        config.validate()?;
        let contents = serde_json::to_vec_pretty(config)?;
        if contents.len() as u64 > MAX_STATE_BYTES {
            return Err(StateError::Invalid("serialized state exceeds 64 KiB"));
        }

        let temporary = self
            .directory
            .join(format!(".state.json.tmp-{}", std::process::id()));
        let result = (|| -> Result<(), StateError> {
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
            fs::rename(&temporary, self.state_path())?;
            File::open(&self.directory)?.sync_all()?;
            Ok(())
        })();

        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }

    fn state_path(&self) -> PathBuf {
        self.directory.join("state.json")
    }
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
            let path =
                std::env::temp_dir().join(format!("vernux-state-test-{}-{id}", std::process::id()));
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
    fn initializes_defaults_and_persists_changes() {
        let directory = TestDirectory::new();
        let store = StateStore::open(&directory.0).unwrap();
        let mut config = store.load_or_initialize().unwrap();
        assert_eq!(config, SystemConfig::default());

        config.revision = 1;
        config.preferences.theme = Theme::Dark;
        config.preferences.locale = "fil-PH".to_owned();
        store.save(&config).unwrap();

        let reopened = StateStore::open(&directory.0)
            .unwrap()
            .load_or_initialize()
            .unwrap();
        assert_eq!(reopened, config);
    }

    #[test]
    fn rejects_unknown_schema_versions_without_overwriting_state() {
        let directory = TestDirectory::new();
        fs::create_dir_all(&directory.0).unwrap();
        fs::write(
            directory.0.join("state.json"),
            r#"{"schema_version":99,"revision":0,"preferences":{"theme":"system","locale":"en-US","reduce_motion":false}}"#,
        )
        .unwrap();

        let store = StateStore::open(&directory.0).unwrap();
        assert!(matches!(
            store.load_or_initialize(),
            Err(StateError::UnsupportedVersion(99))
        ));
        assert!(directory.0.join("state.json").exists());
    }

    #[test]
    fn rejects_invalid_locale_and_oversized_state() {
        let directory = TestDirectory::new();
        let store = StateStore::open(&directory.0).unwrap();
        let mut config = SystemConfig::default();
        config.preferences.locale = "../outside".to_owned();
        assert!(store.save(&config).is_err());

        fs::write(directory.0.join("state.json"), vec![b'x'; 65 * 1024]).unwrap();
        assert!(store.load_or_initialize().is_err());
    }
}
