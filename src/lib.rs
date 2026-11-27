#![forbid(unsafe_code)]
//! SigmaOS Proton integration: manage Proton versions and Steam game compatibility.

use thiserror::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Error)]
pub enum ProtonError {
    #[error("version not found: {0}")]
    VersionNotFound(String),
    #[error("game not registered: {0}")]
    GameNotRegistered(u32),
    #[error("invalid state: {0}")]
    InvalidState(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProtonVersion {
    pub id: String,
    pub path: String,
    pub is_default: bool,
}

impl ProtonVersion {
    pub fn new(id: &str, path: &str) -> Self {
        Self { id: id.to_string(), path: path.to_string(), is_default: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtonGame {
    pub steam_app_id: u32,
    pub name: String,
    pub proton_version: String,
    pub enabled: bool,
}

impl ProtonGame {
    pub fn new(steam_app_id: u32, name: &str, proton_version: &str) -> Self {
        Self { steam_app_id, name: name.to_string(), proton_version: proton_version.to_string(), enabled: true }
    }
}

pub struct ProtonManager {
    versions: Vec<ProtonVersion>,
    games: Vec<ProtonGame>,
}

impl ProtonManager {
    pub fn new() -> Self { Self { versions: Vec::new(), games: Vec::new() } }

    pub fn add_version(&mut self, v: ProtonVersion) { self.versions.push(v); }

    pub fn set_default(&mut self, id: &str) -> Result<(), ProtonError> {
        let found = self.versions.iter_mut().find(|v| v.id == id);
        match found {
            Some(v) => { v.is_default = true; Ok(()) }
            None => Err(ProtonError::VersionNotFound(id.to_string())),
        }
    }

    pub fn register_game(&mut self, game: ProtonGame) { self.games.push(game); }

    pub fn get_game(&self, app_id: u32) -> Result<&ProtonGame, ProtonError> {
        self.games.iter().find(|g| g.steam_app_id == app_id)
            .ok_or(ProtonError::GameNotRegistered(app_id))
    }

    pub fn list_versions(&self) -> &[ProtonVersion] { &self.versions }
    pub fn list_games(&self) -> &[ProtonGame] { &self.games }
}

impl Default for ProtonManager { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_version_and_set_default_aaa() {
        // Arrange
        let mut mgr = ProtonManager::new();
        let v = ProtonVersion::new("proton-9", "/usr/share/proton-9");
        // Act
        mgr.add_version(v);
        mgr.set_default("proton-9").unwrap();
        // Assert
        assert!(mgr.list_versions()[0].is_default);
    }

    #[test]
    fn test_register_and_get_game_aaa() {
        // Arrange
        let mut mgr = ProtonManager::new();
        let game = ProtonGame::new(730, "Counter-Strike 2", "proton-9");
        // Act
        mgr.register_game(game);
        let g = mgr.get_game(730).unwrap();
        // Assert
        assert_eq!(g.name, "Counter-Strike 2");
        assert!(g.enabled);
    }

    #[test]
    fn test_version_not_found_aaa() {
        // Arrange
        let mut mgr = ProtonManager::new();
        // Act
        let result = mgr.set_default("proton-99");
        // Assert
        assert!(matches!(result, Err(ProtonError::VersionNotFound(_))));
    }

    #[test]
    fn test_game_not_registered_aaa() {
        // Arrange
        let mgr = ProtonManager::new();
        // Act
        let result = mgr.get_game(99999);
        // Assert
        assert!(matches!(result, Err(ProtonError::GameNotRegistered(99999))));
    }
}
