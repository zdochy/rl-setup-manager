//! Detects whether the game is running, from the OS process list only.
//! No process is opened, read or touched: this is the same list Task Manager shows.

use serde::Serialize;
use std::ffi::OsStr;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

const GAME_PROCESS: &str = "RocketLeague.exe";

/// `Unknown` means the process list could not be read. Callers must treat it
/// like `Running`: never write game files unless the state is `Closed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameStatus {
    Closed,
    Running,
    Unknown,
}

fn is_game_process(name: &OsStr) -> bool {
    name.to_str()
        .is_some_and(|n| n.eq_ignore_ascii_case(GAME_PROCESS))
}

pub fn status() -> GameStatus {
    let Ok(mut sys) = System::new_with_specifics(RefreshKind::nothing()) else {
        return GameStatus::Unknown;
    };
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    if sys.processes().values().any(|p| is_game_process(p.name())) {
        GameStatus::Running
    } else {
        GameStatus::Closed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_game_process_case_insensitively() {
        assert!(is_game_process(OsStr::new("RocketLeague.exe")));
        assert!(is_game_process(OsStr::new("rocketleague.EXE")));
    }

    #[test]
    fn ignores_other_processes() {
        assert!(!is_game_process(OsStr::new("RocketLeague.exe.bak")));
        assert!(!is_game_process(OsStr::new("Launcher.exe")));
        assert!(!is_game_process(OsStr::new("")));
    }
}
