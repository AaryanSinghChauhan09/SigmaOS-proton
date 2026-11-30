//! sigmaos-proton — SigmaOS compatibility-runtime version/game manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_proton::{ProtonGame, ProtonManager, ProtonVersion}`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/proton.json`.

use serde::{Deserialize, Serialize};
use sigmaos_proton::{ProtonGame, ProtonManager, ProtonVersion};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

#[derive(Serialize, Deserialize, Default)]
struct State {
    versions: Vec<ProtonVersion>,
    games: Vec<ProtonGame>,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/proton.json")
}

fn load() -> State {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str::<State>(&t).ok())
        .unwrap_or_default()
}

fn save(s: &State) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn manager(s: &State) -> ProtonManager {
    let mut m = ProtonManager::new();
    for v in &s.versions {
        m.add_version(v.clone());
    }
    for g in &s.games {
        m.register_game(g.clone());
    }
    m
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-proton <command> [args]");
    eprintln!("commands:");
    eprintln!("  version add <id> <path>");
    eprintln!("  version default <id>");
    eprintln!("  versions");
    eprintln!("  game add <app-id> <name> <version-id>");
    eprintln!("  game get <app-id>");
    eprintln!("  games");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut state = load();
    let result: Result<(), String> = (|| {
        match (args[0].as_str(), args.get(1).map(String::as_str)) {
            ("version", Some("add")) => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-proton version add <id> <path>".into());
                }
                state.versions.retain(|v| v.id != args[2]);
                state.versions.push(ProtonVersion::new(&args[2], &args[3]));
                save(&state)?;
                println!("version '{}' added", args[2]);
            }
            ("version", Some("default")) => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-proton version default <id>".into());
                }
                manager(&state)
                    .set_default(&args[2])
                    .map_err(|e| e.to_string())?;
                for v in &mut state.versions {
                    v.is_default = v.id == args[2];
                }
                save(&state)?;
                println!("default version -> '{}'", args[2]);
            }
            ("versions", _) => {
                for v in manager(&state).list_versions() {
                    println!(
                        "{} {} {}",
                        v.id,
                        v.path,
                        if v.is_default { "[default]" } else { "" }
                    );
                }
            }
            ("game", Some("add")) => {
                if args.len() != 5 {
                    return Err(
                        "usage: sigmaos-proton game add <app-id> <name> <version-id>".into(),
                    );
                }
                let id: u32 = args[2].parse().map_err(|_| "invalid app id".to_string())?;
                state.games.retain(|g| g.steam_app_id != id);
                state.games.push(ProtonGame::new(id, &args[3], &args[4]));
                save(&state)?;
                println!("game '{}' registered", args[3]);
            }
            ("game", Some("get")) => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-proton game get <app-id>".into());
                }
                let id: u32 = args[2].parse().map_err(|_| "invalid app id".to_string())?;
                let m = manager(&state);
                let g = m.get_game(id).map_err(|e| e.to_string())?;
                println!("app_id: {}", g.steam_app_id);
                println!("name: {}", g.name);
                println!("proton_version: {}", g.proton_version);
                println!("enabled: {}", g.enabled);
            }
            ("games", _) => {
                for g in manager(&state).list_games() {
                    println!("{} {} [{}]", g.steam_app_id, g.name, g.proton_version);
                }
            }
            (other, _) => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-proton: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
