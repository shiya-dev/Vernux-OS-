use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

const TOKEN_BYTES: usize = 32;
const TOKEN_HEX_LEN: usize = TOKEN_BYTES * 2;
const DEFAULT_MAX_SESSIONS: usize = 1024;
const MAX_SESSION_LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuthenticatedUser {
    pub user_id: String,
}

struct Session {
    user_id: String,
    expires_at: Instant,
}

/// In-memory session registry. Only SHA-256 token digests are retained;
/// bearer tokens are returned once and must never be logged or persisted.
pub struct SessionManager {
    sessions: Mutex<HashMap<[u8; 32], Session>>,
    lifetime: Duration,
    max_sessions: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    InvalidLifetime,
    InvalidUserId,
    CapacityReached,
    RandomUnavailable,
    Unavailable,
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidLifetime => "session lifetime must be between 1 second and 24 hours",
            Self::InvalidUserId => "user id must be 1-64 safe ASCII characters",
            Self::CapacityReached => "session capacity reached",
            Self::RandomUnavailable => "secure random source unavailable",
            Self::Unavailable => "session registry unavailable",
        };
        f.write_str(message)
    }
}

impl std::error::Error for SessionError {}

impl SessionManager {
    pub fn new(lifetime: Duration) -> Result<Self, SessionError> {
        Self::with_capacity(lifetime, DEFAULT_MAX_SESSIONS)
    }

    pub fn with_capacity(lifetime: Duration, max_sessions: usize) -> Result<Self, SessionError> {
        if lifetime < Duration::from_secs(1) || lifetime > MAX_SESSION_LIFETIME || max_sessions == 0
        {
            return Err(SessionError::InvalidLifetime);
        }

        Ok(Self {
            sessions: Mutex::new(HashMap::new()),
            lifetime,
            max_sessions,
        })
    }

    /// Creates a session and returns its one-time, 256-bit bearer token.
    pub fn create(&self, user_id: &str) -> Result<String, SessionError> {
        if !valid_user_id(user_id) {
            return Err(SessionError::InvalidUserId);
        }

        let mut random = [0_u8; TOKEN_BYTES];
        getrandom::fill(&mut random).map_err(|_| SessionError::RandomUnavailable)?;
        let token = encode_hex(&random);
        let digest: [u8; 32] = Sha256::digest(random).into();

        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| SessionError::Unavailable)?;
        let now = Instant::now();
        sessions.retain(|_, session| session.expires_at > now);
        if sessions.len() >= self.max_sessions {
            return Err(SessionError::CapacityReached);
        }

        sessions.insert(
            digest,
            Session {
                user_id: user_id.to_owned(),
                expires_at: now + self.lifetime,
            },
        );
        Ok(token)
    }

    /// Validates a token without retaining or returning the bearer secret.
    pub fn validate(&self, token: &str) -> Option<AuthenticatedUser> {
        let bytes = decode_hex(token)?;
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        let mut sessions = self.sessions.lock().ok()?;
        let now = Instant::now();

        if sessions.get(&digest)?.expires_at <= now {
            sessions.remove(&digest);
            return None;
        }

        sessions.get(&digest).map(|session| AuthenticatedUser {
            user_id: session.user_id.clone(),
        })
    }

    /// Revokes a session. Returns false for malformed or unknown tokens.
    pub fn revoke(&self, token: &str) -> bool {
        let Some(bytes) = decode_hex(token) else {
            return false;
        };
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        self.sessions
            .lock()
            .map(|mut sessions| sessions.remove(&digest).is_some())
            .unwrap_or(false)
    }

    pub fn active_sessions(&self) -> Result<usize, SessionError> {
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| SessionError::Unavailable)?;
        let now = Instant::now();
        sessions.retain(|_, session| session.expires_at > now);
        Ok(sessions.len())
    }
}

fn valid_user_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

fn encode_hex(bytes: &[u8; TOKEN_BYTES]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(TOKEN_HEX_LEN);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn decode_hex(value: &str) -> Option<[u8; TOKEN_BYTES]> {
    if value.len() != TOKEN_HEX_LEN {
        return None;
    }

    let mut output = [0_u8; TOKEN_BYTES];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        output[index] = (hex_value(pair[0])? << 4) | hex_value(pair[1])?;
    }
    Some(output)
}

fn hex_value(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_validates_and_revokes_session() {
        let manager = SessionManager::new(Duration::from_secs(60)).unwrap();
        let token = manager.create("local-user").unwrap();

        assert_eq!(token.len(), TOKEN_HEX_LEN);
        assert_eq!(
            manager.validate(&token),
            Some(AuthenticatedUser {
                user_id: "local-user".to_owned()
            })
        );
        assert!(manager.revoke(&token));
        assert_eq!(manager.validate(&token), None);
        assert!(!manager.revoke(&token));
    }

    #[test]
    fn rejects_malformed_tokens_and_user_ids() {
        let manager = SessionManager::new(Duration::from_secs(60)).unwrap();
        assert_eq!(manager.validate("not-a-token"), None);
        assert!(!manager.revoke("not-a-token"));
        assert_eq!(manager.create("../admin"), Err(SessionError::InvalidUserId));
    }

    #[test]
    fn enforces_session_capacity_and_expires_sessions() {
        let manager = SessionManager::with_capacity(Duration::from_secs(1), 1).unwrap();
        let token = manager.create("user-a").unwrap();
        assert_eq!(manager.create("user-b"), Err(SessionError::CapacityReached));
        assert_eq!(manager.active_sessions().unwrap(), 1);

        std::thread::sleep(Duration::from_millis(1100));
        assert_eq!(manager.validate(&token), None);
        assert_eq!(manager.active_sessions().unwrap(), 0);
    }

    #[test]
    fn rejects_unsafe_session_configuration() {
        assert!(SessionManager::new(Duration::ZERO).is_err());
        assert!(SessionManager::with_capacity(Duration::from_secs(30), 0).is_err());
        assert!(SessionManager::new(Duration::from_secs(24 * 60 * 60 + 1)).is_err());
    }
}
