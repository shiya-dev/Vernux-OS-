use serde::Deserialize;
use std::path::Path;

/// Declarative application metadata. This type does not launch applications.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AppManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub executable: String,
    #[serde(default)]
    pub args: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ManifestError {
    InvalidJson,
    InvalidId,
    InvalidName,
    InvalidVersion,
    ExecutableMustBeAbsolute,
    InvalidArgument,
    TooManyArguments,
}

impl AppManifest {
    pub fn parse(input: &str) -> Result<Self, ManifestError> {
        let manifest: Self = serde_json::from_str(input).map_err(|_| ManifestError::InvalidJson)?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), ManifestError> {
        let id_ok = !self.id.is_empty()
            && self.id.len() <= 64
            && self
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
        if !id_ok {
            return Err(ManifestError::InvalidId);
        }
        if self.name.trim().is_empty() || self.name.len() > 80 || self.name.contains('\0') {
            return Err(ManifestError::InvalidName);
        }
        if self.version.trim().is_empty() || self.version.len() > 32 || self.version.contains('\0')
        {
            return Err(ManifestError::InvalidVersion);
        }
        if !Path::new(&self.executable).is_absolute() || self.executable.contains('\0') {
            return Err(ManifestError::ExecutableMustBeAbsolute);
        }
        if self.args.len() > 64 {
            return Err(ManifestError::TooManyArguments);
        }
        if self
            .args
            .iter()
            .any(|arg| arg.len() > 4096 || arg.contains('\0'))
        {
            return Err(ManifestError::InvalidArgument);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"{
        "id":"org.vernux.settings",
        "name":"Settings",
        "version":"0.1.0",
        "executable":"/usr/bin/vernux-settings",
        "args":["--profile","default"]
    }"#;

    #[test]
    fn parses_valid_manifest_without_shell_interpretation() {
        let manifest = AppManifest::parse(VALID).unwrap();
        assert_eq!(manifest.id, "org.vernux.settings");
        assert_eq!(manifest.args, ["--profile", "default"]);
    }


    #[test]
    fn rejects_unknown_manifest_fields() {
        let input = VALID.replace(
            "\"args\":[\"--profile\",\"default\"]",
            "\"args\":[\"--profile\",\"default\"],\"run_as_root\":true",
        );
        assert_eq!(AppManifest::parse(&input), Err(ManifestError::InvalidJson));
    }

    #[test]
    fn rejects_uppercase_or_whitespace_in_ids() {
        let input = VALID.replace("org.vernux.settings", "Org Vernux");
        assert_eq!(AppManifest::parse(&input), Err(ManifestError::InvalidId));
    }

    #[test]
    fn rejects_relative_executable_paths() {
        let input = VALID.replace("/usr/bin/vernux-settings", "../vernux-settings");
        assert_eq!(
            AppManifest::parse(&input),
            Err(ManifestError::ExecutableMustBeAbsolute)
        );
    }

    #[test]
    fn rejects_excessive_argument_count() {
        let mut manifest = AppManifest::parse(VALID).unwrap();
        manifest.args = vec!["x".to_owned(); 65];
        assert_eq!(manifest.validate(), Err(ManifestError::TooManyArguments));
    }
}
