//! Offline play and unsigned-developer policy for CLI Play.
use super::*;

/// [`client`] for the offline profile. `who` (`play --account`) is accepted so existing commands
/// keep working: in this fork the offline profile's own name always plays.
pub fn client_as(tag: &str, who: Option<&str>) -> Result<Command, String> {
    if let Some(error) = game_architecture_launch_error(tag) {
        return Err(error);
    }
    let session = if crate::developer_offline::enabled(tag) && who.is_none() {
        crate::developer_offline::require_capability(tag)?;
        None
    } else {
        Some(account::session_for_game(&game_home()).map_err(|refused| refused.to_string())?)
    };
    if let Err(e) = need_prepared(tag) {
        return Err(e);
    }
    play_step("checking the game's assets");
    complete_assets(tag);
    crate::browser::horizon::before_play(&game_home());
    let mut cmd = client_command(tag);
    if let Some(session) = session {
        cmd.envs(session.env);
        if let Some(e) = session.offline {
            eprintln!("Playing offline: {e}");
        }
    } else {
        crate::developer_offline::mark(&mut cmd);
        eprintln!("{}", crate::i18n::tr(crate::developer_offline::NOTICE));
    }
    append_game_args(&mut cmd);
    Ok(cmd)
}
