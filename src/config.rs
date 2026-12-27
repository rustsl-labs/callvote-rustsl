//! `config.toml`, with the keys of the original.
use sl_plugin::prelude::*;

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub is_enabled: bool,
    pub enable_queue: bool,
    pub enable_kick: bool,
    pub enable_ff: bool,
    pub enable_kill: bool,
    pub enable_nuke: bool,
    pub enable_respawn_wave: bool,
    pub enable_round_restart: bool,
    /// In seconds.
    pub vote_duration: u32,
    /// How many votes each player can call.
    pub max_amount_of_votes_per_round: u32,
    /// How many seconds of the round have to pass before each kind of vote.
    pub max_wait_ff: f32,
    pub max_wait_kill: f32,
    pub max_wait_kick: f32,
    pub max_wait_nuke: f32,
    pub max_wait_respawn_wave: f32,
    pub max_wait_restart_round: f32,
    /// How many percent of the players have to agree.
    pub threshold_kick: u32,
    pub threshold_ff: u32,
    pub threshold_kill: u32,
    pub threshold_nuke: u32,
    pub threshold_respawn_wave: u32,
    pub threshold_restart_round: u32,
    /// 0 fits the size to the length of the message.
    pub message_size: u32,
    /// How often the message is sent again, in seconds.
    pub refresh_interval: f32,
    /// In seconds.
    pub final_results_duration: u16,
    pub queue_size: usize,
    pub discord_webhook: String,
    /// Whether there are keybinds in the server-specific settings.
    pub enable_s_s_menu: bool,
    pub header_setting_id: i32,
    pub yes_keybind_setting_id: i32,
    pub no_keybind_setting_id: i32,
    pub mtf_keybind_setting_id: i32,
    pub ci_keybind_setting_id: i32,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            is_enabled: true,
            enable_queue: true,
            enable_kick: true,
            enable_ff: true,
            enable_kill: true,
            enable_nuke: true,
            enable_respawn_wave: true,
            enable_round_restart: true,
            vote_duration: 30,
            max_amount_of_votes_per_round: 10,
            max_wait_ff: 0.,
            max_wait_kill: 0.,
            max_wait_kick: 0.,
            max_wait_nuke: 0.,
            max_wait_respawn_wave: 0.,
            max_wait_restart_round: 0.,
            threshold_kick: 30,
            threshold_ff: 30,
            threshold_kill: 30,
            threshold_nuke: 30,
            threshold_respawn_wave: 30,
            threshold_restart_round: 30,
            message_size: 0,
            refresh_interval: 1.,
            final_results_duration: 5,
            queue_size: 5,
            discord_webhook: String::new(),
            enable_s_s_menu: true,
            header_setting_id: 887,
            yes_keybind_setting_id: 888,
            no_keybind_setting_id: 889,
            mtf_keybind_setting_id: 890,
            ci_keybind_setting_id: 891,
        }
    }
}
