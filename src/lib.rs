//! Lets players call votes, like in the games of the Source engine.
//!
//! A port of [Callvote](https://github.com/Callvote/Callvote) 6.9.0 by PatPeter and Unbistrackted.
use sl_plugin::prelude::*;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use timer::Timer;

mod commands;
mod config;
#[cfg(test)]
mod tests;
mod translation;
mod vote;
mod web;

use config::Config;
use translation::{fill, Translation};
use vote::{Kind, Vote};

const NAME: &str = "Callvote";
/// How long a new vote is on the screen before the counting starts, in seconds.
const OPENING: f32 = 5.;
/// The shortest `refresh_interval`.
const SHORTEST_REFRESH: f32 = 0.1;

pub struct Callvote {
    config: Config,
    text: Translation,
    /// Holds `translation.toml`.
    folder: PathBuf,
    current: Option<Vote>,
    queue: VecDeque<Vote>,
    paused: bool,
    /// Runs while the results of the last vote are on the screen.
    rest: Option<Timer>,
    /// How many votes each player called in this round.
    called: HashMap<Player, u32>,
    /// What friendly fire was before the first vote about it.
    friendly_fire: Option<bool>,
}

impl Plugin for Callvote {
    type Config = Config;

    fn enable(config: Config, hooks: &mut Hooks<Self>) -> Result<Self> {
        let folder = sl_plugin::config_dir();
        let plugin = Self::new(config, Translation::load(&folder)?, folder);
        if !plugin.config.is_enabled {
            info!("is_enabled is false in the config, so this does nothing");
            return Ok(plugin);
        }
        let command = Command::new("callvote").alias("cv").usage("help").client();
        let command = command.description("Enables player to call votes, manage the queue and more!");
        hooks.command(command, |p, call| p.command(call).map_err(Into::into));
        hooks.on(Self::typed);
        hooks.on(Self::pressed);
        hooks.on(|p, _: &mut RoundEnded| p.end_round());
        hooks.on(|p, _: &mut RoundRestarted| p.forget_round());
        plugin.show_menu();
        Ok(plugin)
    }

    fn disable(&mut self) {
        self.forget_round();
    }
}

impl Callvote {
    fn new(config: Config, text: Translation, folder: PathBuf) -> Self {
        Self {
            config,
            text,
            folder,
            current: None,
            queue: VecDeque::new(),
            paused: false,
            rest: None,
            called: HashMap::new(),
            friendly_fire: None,
        }
    }

    /// Starts a vote or puts it in the queue. The answer is for the player.
    fn call_vote(&mut self, vote: Vote) -> Result<String, String> {
        if self.config.enable_queue {
            if self.queue.len() >= self.config.queue_size {
                return Err(self.text.queue_is_full.clone());
            }
            if self.paused {
                return Err(self.text.queue_disabled.clone());
            }
        } else if self.current.is_some() {
            return Err(self.text.vote_in_progress.clone());
        }
        let limited = |p: &Player| !p.has_permission("cv.bypass") && !p.has_permission("cv.unlimitedvotes");
        if let Some(caller) = vote.caller.filter(limited) {
            let called = self.called.entry(caller).or_default();
            if *called >= self.config.max_amount_of_votes_per_round {
                return Err(self.text.max_vote.clone());
            }
            *called += 1;
        }
        self.queue.push_back(vote);
        Ok(if self.start_next() { &self.text.vote_started } else { &self.text.vote_enqueued }.clone())
    }

    /// Whether the next vote of the queue started.
    fn start_next(&mut self) -> bool {
        if self.current.is_some() || self.paused || self.rest.is_some() {
            return false;
        }
        let Some(mut vote) = self.queue.pop_front() else { return false };
        vote.voters = Player::all().into_iter().filter(|p| p.is_verified()).map(|p| (p, None)).collect();
        vote.message = fill(&self.text.asked_question, &[("Question", &vote.question)]);
        for (i, choice) in vote.choices.iter().enumerate() {
            let option = fill(&self.text.options, &[("VoteCommand", &choice.command), ("VoteDetail", &choice.detail)]);
            vote.message += &if i == 0 { format!("|  {option}  |") } else { format!("  {option} |") };
        }
        self.show(&vote, &vote.message, OPENING);
        vote.timer = Some(timer::after(OPENING, |p: &mut Self| {
            p.refresh();
            if let Some(vote) = &mut p.current {
                vote.timer = Some(timer::every(p.config.refresh_interval.max(SHORTEST_REFRESH), Self::refresh));
            }
        }));
        self.current = Some(vote);
        true
    }

    /// Shows the votes so far, until the time is over.
    fn refresh(&mut self) {
        let Some(vote) = &mut self.current else { return };
        if vote.elapsed > self.config.vote_duration as f32 {
            return self.finish();
        }
        let interval = self.config.refresh_interval.max(SHORTEST_REFRESH);
        vote.elapsed += interval;
        if let Some(vote) = &self.current {
            self.show(vote, &format!("{}\n{}", vote.message, web::counts(&self.text, vote)), interval);
        }
    }

    /// Ends the running vote without a result.
    fn stop(&mut self) -> Option<Vote> {
        let mut vote = self.current.take()?;
        if let Some(timer) = vote.timer.take() {
            timer.cancel();
        }
        Some(vote)
    }

    /// Ends the running vote, does what the players want and goes on with the queue.
    fn finish(&mut self) {
        let Some(vote) = self.stop() else { return };
        let results = self.settle(&vote);
        let seconds = f32::from(self.config.final_results_duration);
        self.show(&vote, &results, seconds);
        let webhook = self.config.discord_webhook.trim().to_owned();
        if !webhook.is_empty() {
            let message = web::message(&self.text, &vote);
            task::spawn(
                move || web::post(&webhook, &message),
                |_: &mut Self, sent| {
                    if let Err(e) = sent {
                        error!("Webhook Error: {e}");
                    }
                },
            );
        }
        if self.config.enable_queue {
            // Broadcasts wait for each other, so the next vote would be late on the screen.
            self.rest = Some(timer::after(seconds, |p: &mut Self| {
                p.rest = None;
                p.start_next();
            }));
        }
    }

    /// Does what the players want. Returns what they get to read.
    fn settle(&mut self, vote: &Vote) -> String {
        let (config, text) = (&self.config, &self.text);
        let (threshold, name, passed, failed) = match &vote.kind {
            Kind::Binary | Kind::Custom => return text.results.clone() + &web::counts(text, vote),
            Kind::RespawnWave => return self.settle_wave(vote),
            Kind::Ff { enable: true } => {
                (config.threshold_ff, "ThresholdFF", &text.enabling_friendly_fire, &text.no_success_full_enable_ff)
            }
            Kind::Ff { enable: false } => {
                (config.threshold_ff, "ThresholdFF", &text.disabling_friendly_fire, &text.no_success_full_disable_ff)
            }
            Kind::Kick(_) => (config.threshold_kick, "ThresholdKick", &text.player_kicked, &text.not_success_full_kick),
            Kind::Kill(_) => (config.threshold_kill, "ThresholdKill", &text.player_killed, &text.no_success_full_kill),
            Kind::Nuke => (config.threshold_nuke, "ThresholdNuke", &text.foundation_nuked, &text.no_success_full_nuke),
            Kind::RestartRound => {
                let threshold = config.threshold_restart_round;
                (threshold, "ThresholdRestartRound", &text.round_restarting, &text.no_success_full_restart)
            }
        };
        let (yes, no) = (0, 1);
        let passes = vote.percent(yes) >= threshold && vote.votes(yes) > vote.votes(no);
        let (offender, reason) = vote.kind.offender().map_or(("", ""), |o| (&o.name, &o.reason));
        let message = fill(
            if passes { passed } else { failed },
            &[
                ("VotePercent", &vote.percent(yes).to_string()),
                ("VoteDetail", &vote.choices[yes].detail),
                (name, &threshold.to_string()),
                ("Player", &vote.caller_name),
                ("Offender", offender),
                ("Reason", reason),
            ],
        );
        if passes {
            self.carry_out(&vote.kind);
        }
        message
    }
    fn carry_out(&mut self, kind: &Kind) {
        match kind {
            Kind::Ff { enable } => {
                self.friendly_fire.get_or_insert_with(server::friendly_fire);
                server::set_friendly_fire(*enable);
            }
            Kind::Kick(offender) => offender.player.kick(&offender.reason),
            Kind::Kill(offender) => offender.player.kill(&offender.reason),
            Kind::Nuke => warhead::detonate(),
            // The end of a round restarts it. There is none in the lobby.
            Kind::RestartRound if round::is_started() => round::end(),
            Kind::RestartRound => round::restart(),
            Kind::Binary | Kind::Custom | Kind::RespawnWave => {}
        }
    }
    fn settle_wave(&self, vote: &Vote) -> String {
        let (no, mtf, ci) = (0, 1, 2);
        let threshold = self.config.threshold_respawn_wave;
        let wave = if vote.votes(ci) > vote.votes(mtf) { ci } else { mtf };
        let passes = vote.votes(wave) > 0 && vote.percent(wave) >= threshold;
        let (choice, text) = match (passes, wave == mtf) {
            (true, true) => (mtf, &self.text.mtf_respawn),
            (true, false) => (ci, &self.text.ci_respawn),
            (false, _) => (no, &self.text.no_success_full_respawn),
        };
        if passes {
            respawn::spawn(if wave == mtf { WaveKind::Ntf } else { WaveKind::Chaos });
        }
        let (percent, threshold) = (vote.percent(choice).to_string(), threshold.to_string());
        let detail = &vote.choices[choice].detail;
        fill(text, &[("VotePercent", &percent), ("VoteDetail", detail), ("ThresholdRespawnWave", &threshold)])
    }

    /// Shows a text to everybody who may vote.
    fn show(&self, vote: &Vote, message: &str, seconds: f32) {
        let size = match self.config.message_size {
            0 => 52u32.saturating_sub(message.chars().count() as u32 / 4).max(30),
            size => size,
        };
        let text = format!("<size={size}>{message}</size>");
        // Broadcasts last whole seconds. One that is too long goes away with the next.
        let whole = seconds.ceil();
        for player in vote.voters.keys() {
            player.broadcast(&text, whole as u16, whole > seconds);
        }
    }

    /// The keybinds in the server-specific settings.
    fn show_menu(&self) {
        let (config, text) = (&self.config, &self.text);
        if !config.enable_s_s_menu {
            return;
        }
        let keybind = |id, key, option: &str| {
            let option = [("Option", option)];
            Setting::keybind(id, fill(&text.vote_keybind, &option), key).hint(fill(&text.keybind_hint, &option))
        };
        let mut menu = vec![
            Setting::new(config.header_setting_id, NAME, SettingKind::Header),
            keybind(config.yes_keybind_setting_id, 'y', &text.detail_yes),
            keybind(config.no_keybind_setting_id, 'u', &text.detail_no),
        ];
        if config.enable_respawn_wave {
            menu.push(keybind(config.mtf_keybind_setting_id, 'i', &text.detail_mtf));
            menu.push(keybind(config.ci_keybind_setting_id, 'o', &text.detail_ci));
        }
        settings::define(menu);
    }
    fn pressed(&mut self, e: &mut PlayerChangedSetting) {
        let (config, text) = (&self.config, &self.text);
        if !config.enable_s_s_menu || e.answer != SettingAnswer::Keybind(true) {
            return;
        }
        let command = match e.id {
            id if id == config.yes_keybind_setting_id => &text.command_yes,
            id if id == config.no_keybind_setting_id => &text.command_no,
            id if id == config.mtf_keybind_setting_id => &text.command_mobile_task_force,
            id if id == config.ci_keybind_setting_id => &text.command_chaos_insurgency,
            _ => return,
        };
        let Some(vote) = &mut self.current else { return };
        if let Some(choice) = vote.find(command) {
            vote.choose(e.player, choice);
        }
    }
    /// Commands cannot come and go with a vote, so `.yes` becomes `.callvote vote yes`.
    fn typed(&mut self, e: &mut CommandExecuting) {
        let vote = self.current.as_ref().filter(|_| e.origin == CommandOrigin::ClientConsole);
        if vote.is_some_and(|v| v.find(&e.name).is_some()) {
            let option = std::mem::replace(&mut e.name, "callvote".into());
            e.args = vec!["vote".into(), option];
        }
    }

    /// The running vote counts with what it has.
    fn end_round(&mut self) {
        self.queue.clear();
        self.called.clear();
        self.paused = false;
        self.finish();
    }
    fn forget_round(&mut self) {
        self.stop();
        self.queue.clear();
        self.called.clear();
        self.paused = false;
        if let Some(rest) = self.rest.take() {
            rest.cancel();
        }
        if let Some(before) = self.friendly_fire.take() {
            server::set_friendly_fire(before);
        }
    }
}

sl_plugin::export_plugin!(Callvote, NAME);
