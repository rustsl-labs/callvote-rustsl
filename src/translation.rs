//! `translation.toml`: every text players see, in the language of the server.
use sl_plugin::prelude::*;
use std::path::Path;

/// The languages the plugin brings along.
const LANGUAGES: [(&str, &str); 7] = [
    ("english", include_str!("../translations/english.toml")),
    ("chinese", include_str!("../translations/chinese.toml")),
    ("french", include_str!("../translations/french.toml")),
    ("polish", include_str!("../translations/polish.toml")),
    ("portuguese", include_str!("../translations/portuguese.toml")),
    ("russian", include_str!("../translations/russian.toml")),
    ("turkish", include_str!("../translations/turkish.toml")),
];
const COUNTRIES: [(&str, &str); 12] = [
    ("en", "english"),
    ("cn", "chinese"),
    ("br", "portuguese"),
    ("pt", "portuguese"),
    ("ru", "russian"),
    ("kz", "russian"),
    ("by", "russian"),
    ("ua", "russian"),
    ("fr", "french"),
    ("tr", "turkish"),
    ("cy", "turkish"),
    ("pl", "polish"),
];

/// Finds a language by its name or by the code of a country.
pub fn language(name: &str) -> Option<&'static str> {
    let is = |other: &str| other.eq_ignore_ascii_case(name.trim());
    let country = COUNTRIES.iter().find(|c| is(c.0)).map(|c| c.1);
    country.or_else(|| LANGUAGES.iter().find(|l| is(l.0)).map(|l| l.0))
}

/// Puts values in the places of a text, which look like `%Player%`.
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(text.to_owned(), |text, (name, value)| text.replace(&format!("%{name}%"), value))
}

#[derive(Deserialize)]
pub struct Translation {
    pub asked_question: String,
    pub results: String,
    pub option_and_counter: String,
    pub options: String,
    pub detail_yes: String,
    pub detail_no: String,
    pub detail_mtf: String,
    pub detail_ci: String,
    pub asked_custom: String,
    pub asked_to_kill: String,
    pub asked_to_respawn: String,
    pub asked_to_nuke: String,
    pub asked_to_disable_ff: String,
    pub asked_to_enable_ff: String,
    pub asked_to_kick: String,
    pub asked_to_restart: String,
    pub player_killed: String,
    pub round_restarting: String,
    pub foundation_nuked: String,
    pub ci_respawn: String,
    pub enabling_friendly_fire: String,
    pub disabling_friendly_fire: String,
    pub mtf_respawn: String,
    pub player_kicked: String,
    pub not_success_full_kick: String,
    pub no_success_full_respawn: String,
    pub no_success_full_nuke: String,
    pub no_success_full_kill: String,
    pub no_success_full_restart: String,
    pub no_success_full_enable_ff: String,
    pub no_success_full_disable_ff: String,
    pub vote_started: String,
    pub no_vote_in_progress: String,
    pub wait_to_vote: String,
    pub pass_reason: String,
    pub less_than_two_options: String,
    pub duplicate_command: String,
    pub queue_disabled: String,
    pub queue_cleared: String,
    pub queue_paused: String,
    pub queue_resumed: String,
    pub removed_from_queue: String,
    pub no_vote_in_queue: String,
    pub queue_is_full: String,
    pub vote_enqueued: String,
    pub type_not_found: String,
    pub invalid_argument: String,
    pub translation_changed: String,
    pub vote_respawn_wave_disabled: String,
    pub vote_kick_disabled: String,
    pub vote_kill_disabled: String,
    pub vote_nuke_disabled: String,
    pub vote_f_f_disabled: String,
    pub vote_restart_round_disabled: String,
    pub player_not_found: String,
    pub no_option_available: String,
    pub already_voted: String,
    pub vote_accepted: String,
    pub no_permission: String,
    pub vote_stoped: String,
    pub max_vote: String,
    pub vote_in_progress: String,
    pub players_with_same_name: String,
    pub wrong_syntax: String,
    pub vote_keybind: String,
    pub keybind_hint: String,
    pub command_yes: String,
    pub command_no: String,
    pub command_chaos_insurgency: String,
    pub command_mobile_task_force: String,
    pub webhook_title: String,
    pub webhook_player: String,
    pub webhook_question: String,
    pub webhook_votes: String,
}
impl Translation {
    /// Reads the file, and writes the English one if there is none.
    pub fn load(folder: &Path) -> Result<Self> {
        let path = folder.join("translation.toml");
        match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()).into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::change(folder, "english"),
            Err(e) => Err(format!("{}: {e}", path.display()).into()),
        }
    }
    /// Replaces the file with the one of another language.
    pub fn change(folder: &Path, language: &str) -> Result<Self> {
        let (_, text) = LANGUAGES.iter().find(|l| l.0 == language).ok_or("no such language")?;
        std::fs::create_dir_all(folder)?;
        std::fs::write(folder.join("translation.toml"), text)?;
        Self::parse(text)
    }
    /// What a text lacks stays English.
    fn parse(text: &str) -> Result<Self> {
        let mut table: toml::Table = LANGUAGES[0].1.parse()?;
        table.extend(text.parse::<toml::Table>()?);
        Ok(table.try_into()?)
    }
}
