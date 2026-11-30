#![forbid(unsafe_code)]
//! SigmaOS Proton integration: manage Proton versions and Steam game compatibility.

use serde::{Deserialize, Serialize};
use thiserror::Error;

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
        Self {
            id: id.to_string(),
            path: path.to_string(),
            is_default: false,
        }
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
        Self {
            steam_app_id,
            name: name.to_string(),
            proton_version: proton_version.to_string(),
            enabled: true,
        }
    }
}

pub struct ProtonManager {
    versions: Vec<ProtonVersion>,
    games: Vec<ProtonGame>,
}

impl ProtonManager {
    pub fn new() -> Self {
        Self {
            versions: Vec::new(),
            games: Vec::new(),
        }
    }

    pub fn add_version(&mut self, v: ProtonVersion) {
        self.versions.push(v);
    }

    pub fn set_default(&mut self, id: &str) -> Result<(), ProtonError> {
        let found = self.versions.iter_mut().find(|v| v.id == id);
        match found {
            Some(v) => {
                v.is_default = true;
                Ok(())
            }
            None => Err(ProtonError::VersionNotFound(id.to_string())),
        }
    }

    pub fn register_game(&mut self, game: ProtonGame) {
        self.games.push(game);
    }

    pub fn get_game(&self, app_id: u32) -> Result<&ProtonGame, ProtonError> {
        self.games
            .iter()
            .find(|g| g.steam_app_id == app_id)
            .ok_or(ProtonError::GameNotRegistered(app_id))
    }

    pub fn list_versions(&self) -> &[ProtonVersion] {
        &self.versions
    }
    pub fn list_games(&self) -> &[ProtonGame] {
        &self.games
    }
}

impl Default for ProtonManager {
    fn default() -> Self {
        Self::new()
    }
}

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

    #[test]
    fn test_version_not_default_initially_aaa() {
        // Arrange / Act
        let v = ProtonVersion::new("proton-8", "/opt/proton-8");
        // Assert
        assert!(!v.is_default);
        assert_eq!(v.path, "/opt/proton-8");
    }

    #[test]
    fn test_game_enabled_by_default_aaa() {
        // Arrange / Act
        let g = ProtonGame::new(570, "Dota 2", "proton-9");
        // Assert
        assert!(g.enabled);
        assert_eq!(g.steam_app_id, 570);
    }

    #[test]
    fn test_list_games_after_register_aaa() {
        // Arrange
        let mut mgr = ProtonManager::new();
        // Act
        mgr.register_game(ProtonGame::new(730, "CS2", "proton-9"));
        // Assert
        assert_eq!(mgr.list_games().len(), 1);
    }

    #[test]
    fn test_set_default_marks_only_target_aaa() {
        // Arrange
        let mut mgr = ProtonManager::new();
        mgr.add_version(ProtonVersion::new("p1", "/p1"));
        mgr.add_version(ProtonVersion::new("p2", "/p2"));
        // Act
        mgr.set_default("p2").unwrap();
        // Assert
        let versions = mgr.list_versions();
        assert!(versions.iter().find(|v| v.id == "p2").unwrap().is_default);
        assert!(!versions.iter().find(|v| v.id == "p1").unwrap().is_default);
    }
}
