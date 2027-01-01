use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

use fs2::FileExt;
use rpassword::prompt_password;
use vernux_core::identity::IdentityStore;

fn state_directory() -> io::Result<PathBuf> {
    if let Some(path) = env::var_os("VERNUX_STATE_DIR") {
        return Ok(PathBuf::from(path));
    }
    if let Some(path) = env::var_os("XDG_STATE_HOME") {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "XDG_STATE_HOME must be an absolute path",
            ));
        }
        return Ok(path.join("vernux"));
    }
    let home = env::var_os("HOME")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
    Ok(PathBuf::from(home).join(".local/state/vernux"))
}

fn bootstrap_identity(
    directory: impl AsRef<Path>,
    user_id: &str,
    password: &str,
    confirmation: &str,
) -> Result<(), String> {
    if password != confirmation {
        return Err("passwords do not match".to_owned());
    }

    let directory = directory.as_ref();
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))
            .map_err(|error| error.to_string())?;
    }

    // The advisory lock serializes bootstrap attempts across processes. Reopen
    // the identity store only after acquiring it so the account count is fresh.
    let lock_path = directory.join(".bootstrap.lock");
    let lock = {
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options
            .open(lock_path)
            .map_err(|error| error.to_string())?
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            directory.join(".bootstrap.lock"),
            fs::Permissions::from_mode(0o600),
        )
        .map_err(|error| error.to_string())?;
    }
    FileExt::lock_exclusive(&lock).map_err(|error| error.to_string())?;

    let store = IdentityStore::open(directory).map_err(|error| error.to_string())?;
    if store.account_count().map_err(|error| error.to_string())? != 0 {
        return Err("bootstrap is already complete; an account already exists".to_owned());
    }

    store
        .enroll(user_id, password)
        .map_err(|error| error.to_string())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 || args[0] != "bootstrap" {
        eprintln!("Usage: vernux-admin bootstrap <user-id>");
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid command").into());
    }

    let password = prompt_password("New password: ")?;
    let confirmation = prompt_password("Confirm password: ")?;
    bootstrap_identity(state_directory()?, &args[1], &password, &confirmation)
        .map_err(io::Error::other)?;
    println!("Vernux first account created successfully.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vernux-admin: {error}");
            ExitCode::FAILURE
        }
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
            let path = env::temp_dir().join(format!(
                "vernux-bootstrap-test-{}-{id}",
                std::process::id()
            ));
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
    fn creates_only_the_first_local_account() {
        let directory = TestDirectory::new();
        bootstrap_identity(
            &directory.0,
            "local_owner",
            "correct horse battery",
            "correct horse battery",
        )
        .unwrap();

        let store = IdentityStore::open(&directory.0).unwrap();
        assert_eq!(store.account_count().unwrap(), 1);
        assert!(store.verify("local_owner", "correct horse battery").is_some());

        let error = bootstrap_identity(
            &directory.0,
            "second_owner",
            "another correct password",
            "another correct password",
        )
        .unwrap_err();
        assert!(error.contains("already complete"));
        assert_eq!(store.account_count().unwrap(), 1);
    }

    #[test]
    fn rejects_mismatched_password_confirmation() {
        let directory = TestDirectory::new();
        let error = bootstrap_identity(
            &directory.0,
            "local_owner",
            "correct horse battery",
            "different password",
        )
        .unwrap_err();
        assert!(error.contains("do not match"));
        assert!(!directory.0.exists());
    }
}
