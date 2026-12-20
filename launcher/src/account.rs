//! The offline profile of Horizon Offline Launcher.
//!
//! This fork has no Microsoft account: no OAuth sign-in, no Xbox Live / XSTS / Minecraft
//! services calls, no owner gate and no Microsoft token storage. The player has one local
//! profile: a nickname (3 to 16 ASCII letters, digits or `_`), an offline UUID derived from it
//! the vanilla way and optional skin/cape PNGs kept by the launcher (`launcher::skins`).
//!
//! Play starts the game with no session file (`--session-file` is never passed) and the
//! profile's name in `HORIZON_PLAYER_NAME`, which makes the game play offline under that name.
//! The skin/cape are handed over in `HORIZON_OFFLINE_SKIN`, `HORIZON_OFFLINE_SKIN_MODEL` and
//! `HORIZON_OFFLINE_CAPE`.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The profile's name until the player picks their own.
pub const DEFAULT_NAME: &str = "Player";

/// The game's offline player name (`crates/horizon-client/src/game/runtime/launch_options.rs`).
pub const PLAYER_NAME_ENV: &str = "HORIZON_PLAYER_NAME";

/// A player profile, as the launcher shows and remembers it. There are no secrets and no
/// Microsoft fields: `skin` and `cape` stay `None` for the offline profile (its PNGs are kept in
/// `skins/` and passed to the game through the environment).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Account {
    /// The offline UUID without dashes (32 lowercase hex digits).
    pub uuid: String,
    pub name: String,
    #[serde(default)]
    pub skin: Option<(String, String)>,
    #[serde(default)]
    pub cape: Option<String>,
}

/// Whether `name` can be a player name: 3 to 16 ASCII letters, digits or `_`.
pub fn valid_name(name: &str) -> bool {
    (3..=16).contains(&name.chars().count())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The offline UUID of `name`: UUID v3 (MD5) of `OfflinePlayer:<name>`, as vanilla computes it,
/// written as 32 lowercase hex digits without dashes (the form [`Account::uuid`] uses).
pub fn offline_uuid(name: &str) -> String {
    format!("{:032x}", horizon_platform::protocol::offline_uuid(name))
}

impl Account {
    /// The offline profile called `name`.
    pub fn offline(name: &str) -> Self {
        Self {
            uuid: offline_uuid(name),
            name: name.to_owned(),
            skin: None,
            cape: None,
        }
    }
}

/// accounts.json: the one offline profile (kept under `accounts` so files written by older
/// Horizon launchers still load), its look and, for files of the older offline launcher, the
/// offline names and looks it kept.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Accounts {
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub selected: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offline: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offline_selected: Option<String>,
    /// Each name's skin and cape (`skins`), by the name in lowercase.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub looks: BTreeMap<String, crate::skins::Look>,
}

impl Default for Accounts {
    fn default() -> Self {
        let account = Account::offline(DEFAULT_NAME);
        Self {
            accounts: vec![account.clone()],
            selected: Some(account.uuid),
            offline: vec![account.name.clone()],
            offline_selected: Some(account.name),
            looks: BTreeMap::new(),
        }
    }
}

impl Accounts {
    pub(crate) fn path() -> PathBuf {
        crate::backend::data_dir().join("accounts.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }

    pub(crate) fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str::<Accounts>(&t).ok())
            .map(Self::normalized)
            .unwrap_or_default()
    }

    /// Exactly one offline profile, named as the file's chosen name when it is a valid player
    /// name, else from the account it had selected (a Horizon launcher's Microsoft profile, or
    /// the older offline launcher's offline name), else [`DEFAULT_NAME`].
    fn normalized(mut self) -> Self {
        let mut looks = std::mem::take(&mut self.looks);
        let selected_name = self
            .selected
            .as_ref()
            .and_then(|uuid| self.accounts.iter().find(|a| &a.uuid == uuid))
            .or_else(|| self.accounts.first())
            .map(|a| a.name.clone());
        let chosen = self
            .offline_selected
            .as_deref()
            .filter(|n| valid_name(n))
            .map(str::to_owned)
            .or(selected_name.filter(|n| valid_name(n)))
            .or_else(|| self.offline.iter().find(|n| valid_name(n)).cloned())
            .unwrap_or_else(|| DEFAULT_NAME.to_owned());
        migrate_look_files(&chosen, &mut looks);
        let account = Account::offline(&chosen);
        Self {
            accounts: vec![account.clone()],
            selected: Some(account.uuid),
            offline: vec![account.name.clone()],
            offline_selected: Some(account.name),
            looks,
        }
    }

    pub(crate) fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // A new file renamed over the old one: a crash or a full disk mid-write leaves the old
        // file, not an empty one that reads as no profile at all.
        let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        if let Err(e) = std::fs::write(&tmp, text + "\n").and_then(|()| std::fs::rename(&tmp, path))
        {
            let _ = std::fs::remove_file(&tmp);
            return Err(e.to_string());
        }
        Ok(())
    }

    /// Kept for callers that saved a renewed Microsoft profile before; there is nothing to renew.
    pub fn save_renewed(&self) -> Result<(), String> {
        self.save()
    }

    /// The profile that plays. [`Accounts`] always carries exactly one.
    pub fn selected(&self) -> Option<&Account> {
        self.selected
            .as_ref()
            .and_then(|uuid| self.accounts.iter().find(|a| &a.uuid == uuid))
            .or_else(|| self.accounts.first())
    }

    /// Find the profile by name (any case) or UUID (with or without dashes).
    pub fn find(&self, who: &str) -> Option<&Account> {
        let undashed = who.replace('-', "").to_lowercase();
        self.accounts
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(who) || a.uuid == undashed)
    }

    /// The name that plays (never empty once loaded).
    pub fn name(&self) -> String {
        self.selected()
            .map(|a| a.name.clone())
            .unwrap_or_else(|| DEFAULT_NAME.to_owned())
    }

    /// Plays as the profile `uuid` (there is one; kept for the `account select` commands).
    pub fn play_as(&mut self, uuid: &str) -> Result<(), String> {
        if self.accounts.iter().any(|a| a.uuid == uuid) {
            self.selected = Some(uuid.to_string());
            Ok(())
        } else {
            Err("There is no such profile.".into())
        }
    }

    /// Renames the profile. Its look (model, skin, cape) moves with it: the look and the PNGs
    /// are kept under the name in lowercase (`skins/<name>.png`, `skins/<name>.cape.png`).
    pub fn rename(&mut self, name: &str) -> Result<(), String> {
        let name = name.trim();
        if !valid_name(name) {
            return Err(
                "A player name is 3 to 16 letters, digits or _ (no spaces, no other symbols)."
                    .into(),
            );
        }
        let old = self.name();
        if old == name {
            return Ok(());
        }
        let dir = crate::skins::dir();
        if let Some(look) = self.looks.remove(&old.to_ascii_lowercase()) {
            self.looks.insert(name.to_ascii_lowercase(), look);
        }
        let (old_skin, old_cape) = crate::skins::files(&dir, &old);
        let (new_skin, new_cape) = crate::skins::files(&dir, name);
        for (from, to) in [(old_skin, new_skin), (old_cape, new_cape)] {
            if from.is_file() {
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::rename(&from, &to);
            }
        }
        let account = Account::offline(name);
        self.accounts = vec![account.clone()];
        self.selected = Some(account.uuid);
        self.offline = vec![account.name.clone()];
        self.offline_selected = Some(account.name);
        Ok(())
    }

    /// The profile's look (the default: classic arms, no skin of its own).
    pub fn look(&self, name: &str) -> crate::skins::Look {
        self.looks
            .get(&name.to_ascii_lowercase())
            .cloned()
            .unwrap_or_default()
    }

    /// Remembers the profile's look; the caller saves.
    pub fn set_look(&mut self, name: &str, look: crate::skins::Look) {
        self.looks.insert(name.to_ascii_lowercase(), look);
    }

    /// The game's `--name` for this run.
    pub fn name_arg(&self) -> Option<&str> {
        self.selected().map(|a| a.name.as_str())
    }

    /// The variables the game gets when this profile plays: its name, and its skin and cape.
    pub fn look_env(&self) -> Vec<(&'static str, String)> {
        let Some(name) = self.name_arg() else {
            return Vec::new();
        };
        let mut env = vec![(PLAYER_NAME_ENV, name.to_owned())];
        env.extend(crate::skins::env(
            &crate::skins::dir(),
            name,
            &self.look(name),
        ));
        env
    }
}

/// Old launchers kept a name's PNGs under that name: for the chosen profile, make sure its look
/// is filed under its lowercase name.
fn migrate_look_files(name: &str, looks: &mut BTreeMap<String, crate::skins::Look>) {
    let key = name.to_ascii_lowercase();
    if looks.contains_key(&key) {
        return;
    }
    if let Some((old_key, look)) = looks
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&key))
        .map(|(k, l)| (k.clone(), l.clone()))
    {
        looks.remove(&old_key);
        looks.insert(key, look);
    }
}

/// What the game about to start gets from the profile. There is never a Microsoft session:
/// `file` stays `None`, and `env` carries the nickname and the look.
#[derive(Debug, Default)]
pub struct GameSession {
    /// Never set in this fork: the game plays offline without `--session-file`.
    pub file: Option<PathBuf>,
    /// Why the profile plays offline, if there is something to say.
    pub offline: Option<String>,
    /// `HORIZON_PLAYER_NAME` and the offline skin/cape variables.
    pub env: Vec<(&'static str, String)>,
}

/// The offline session for the game about to start: no session file, just the profile's name
/// and look in the environment. Never refuses.
pub fn session_for_game(_game_home: &Path) -> Result<GameSession, NoOwner> {
    let accounts = Accounts::load();
    Ok(GameSession {
        file: None,
        offline: None,
        env: accounts.look_env(),
    })
}

/// [`session_for_game`] for one launch as `who` (`play --account`): the offline profile plays
/// whatever name it has; `who` is accepted so existing commands keep working.
pub fn session_for_game_as(_game_home: &Path, _who: &str) -> Result<GameSession, String> {
    session_for_game(_game_home).map_err(|e| e.to_string())
}

/// Kept for the callers that cleaned up unread session files; this fork writes none.
pub fn discard_unread_sessions() {}

/// Kept for the callers that reported an unsaved renewed Microsoft sign-in; there is none.
pub fn take_unsaved() -> Option<String> {
    None
}

/// No profile: kept as the error type of the launch helpers, never returned once a profile is
/// loaded (which always provides a default one).
#[derive(Debug, Default, PartialEq)]
pub struct NoOwner;

impl std::fmt::Display for NoOwner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "No profile.")
    }
}

impl NoOwner {
    /// The same message for the window.
    pub fn in_window(&self) -> String {
        self.to_string()
    }
}

/// Who plays the real Minecraft: Java Edition (a Java instance): the offline profile. Mojang's
/// game takes the token on the command line; an empty token is how an offline launcher starts
/// it. Online-mode servers and Realms check the token with Mojang and will refuse it.
pub fn java_player() -> Result<crate::java_launch::Player, String> {
    let accounts = Accounts::load();
    let account = accounts
        .selected()
        .ok_or_else(|| "No profile.".to_string())?;
    Ok(crate::java_launch::Player {
        name: account.name.clone(),
        uuid: account.uuid.clone(),
        token: String::new(),
        xuid: String::new(),
    })
}

/// A small secret store for the launcher's own non-account tokens (the Tailscale API token of
/// Play with Friends over the internet). It keeps them in `private/tokens.json` under the
/// launcher's data folder, readable by this user only where the system allows it.
pub struct TokenStore;

impl TokenStore {
    fn file() -> PathBuf {
        crate::backend::data_dir().join("private").join("tokens.json")
    }

    fn read(&self) -> BTreeMap<String, String> {
        std::fs::read_to_string(Self::file())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn write(&self, map: &BTreeMap<String, String>) -> Result<(), String> {
        let path = Self::file();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
            }
        }
        let text = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.read().get(key).cloned())
    }

    pub fn set(&self, key: &str, value: &str) -> Result<(), String> {
        let mut map = self.read();
        map.insert(key.to_owned(), value.to_owned());
        self.write(&map)
    }

    pub fn delete(&self, key: &str) -> Result<(), String> {
        let mut map = self.read();
        map.remove(key);
        self.write(&map)
    }

    pub fn persistent(&self) -> bool {
        true
    }
}

/// The launcher's token store ([`TokenStore`]).
pub fn keychain() -> &'static TokenStore {
    static STORE: TokenStore = TokenStore;
    &STORE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_uuids_follow_vanilla() {
        assert_eq!(
            offline_uuid("Notch"),
            "b50ad385829d3141a2167e7d7539ba7f"
        );
        assert_eq!(offline_uuid("Player").len(), 32);
    }

    #[test]
    fn player_names_are_three_to_sixteen_word_characters() {
        assert!(valid_name("Player"));
        assert!(valid_name("A_1"));
        assert!(!valid_name("ab"));
        assert!(!valid_name("this_name_is_too_long"));
        assert!(!valid_name("has space"));
        assert!(!valid_name("юникод"));
    }

    #[test]
    fn a_fresh_profile_is_player() {
        let accounts = Accounts::default();
        assert_eq!(accounts.name(), DEFAULT_NAME);
        assert_eq!(accounts.selected().unwrap().uuid, offline_uuid(DEFAULT_NAME));
        assert_eq!(accounts.selected().unwrap().skin, None);
    }

    #[test]
    fn old_files_migrate_to_one_offline_profile() {
        // The old offline launcher's accounts.json: offline names, a selected one and looks.
        let text = r#"{"accounts":[],"selected":null,"offline":["Steve"],"offline_selected":"Steve","looks":{"steve":{"model":"slim","skin":true}}}"#;
        let accounts: Accounts = serde_json::from_str(text).unwrap();
        let accounts = Accounts::normalized(accounts);
        assert_eq!(accounts.name(), "Steve");
        assert_eq!(accounts.accounts.len(), 1);
        assert_eq!(accounts.look("Steve").model, crate::skins::Model::Slim);
        assert!(accounts.look("Steve").skin);
        // An official launcher's accounts.json with a Microsoft profile: its name is kept.
        let text = r#"{"accounts":[{"uuid":"0123456789abcdef0123456789abcdef","name":"Alex"}],"selected":"0123456789abcdef0123456789abcdef"}"#;
        let accounts = Accounts::normalized(serde_json::from_str(text).unwrap());
        assert_eq!(accounts.name(), "Alex");
        assert_eq!(accounts.accounts.len(), 1);
        assert!(accounts.selected().unwrap().skin.is_none());
        // Garbage falls back to the default name.
        let accounts = Accounts::normalized(serde_json::from_str("{}").unwrap());
        assert_eq!(accounts.name(), DEFAULT_NAME);
    }

    #[test]
    fn the_game_session_carries_the_name_and_never_a_session_file() {
        let dir = std::env::temp_dir();
        let session = session_for_game(&dir).unwrap();
        assert!(session.file.is_none());
        assert!(session
            .env
            .iter()
            .any(|(k, v)| *k == PLAYER_NAME_ENV && !v.is_empty()));
    }
}
