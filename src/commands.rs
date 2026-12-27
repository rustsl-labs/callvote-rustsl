//! `callvote` and everything that can follow it.
use crate::translation::{self, fill, Translation};
use crate::vote::{Choice, Kind, Offender, Vote};
use crate::{web, Callvote};
use sl_plugin::prelude::*;
use std::collections::HashMap;

/// What the sender reads: green or red.
type Answer = std::result::Result<String, String>;

const HELP: &str = "
callvote custom [\"question\"] [command1(detail1)] [command2(detail2)]....
callvote binary [question]
callvote kick [player] [reason]
callvote kill [player] [reason]
callvote nuke
callvote respawnwave
callvote restartround
callvote stopvote
callvote ff
callvote queue [check/clear/pause/removeplayer/removetype/removeindex] [player/type/index]
callvote rig [option]
callvote translation [none/language/countryCode]
<color=red>REMOVE THE SQUARE BRACKETS (-> []) WHEN USING THE COMMAND</color>";

impl Callvote {
    pub fn command(&mut self, call: &CommandCall) -> Answer {
        let Some((name, args)) = call.args.split_first() else { return Err(self.text.wrong_syntax.clone()) };
        match name.to_lowercase().as_str() {
            "binary" | "binario" | "bi" | "b" | "yesno" => self.binary(call, args),
            "custom" | "c" => self.custom(call, args),
            "friendlyfire" | "ff" => self.friendly_fire(call),
            "kick" | "ki" | "k" => self.kick(call, args),
            "kill" | "death" | "kil" => self.kill(call, args),
            "nuke" | "nu" | "bomba" => self.nuke(call),
            "respawnwave" | "respawn" | "wave" => self.respawn_wave(call),
            "restartround" | "restart" | "rround" => self.restart_round(call),
            "queue" | "q" | "que" | "qq" | "list" => self.queue(call, args),
            "rig" | "r" => self.rig(call, args),
            "stopvote" | "stop" => self.stop_vote(call, args),
            "translation" | "ct" | "changet" | "changetranslation" => self.translation(call, args),
            "vote" => self.vote(call, args),
            "help" => Ok(HELP.into()),
            _ => Err(self.text.wrong_syntax.clone()),
        }
    }

    fn binary(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        self.allow(call, "cv.callvotecustom")?;
        let vote = self.ask(call, Kind::Binary, &self.text.asked_custom, &args.join(" "), self.yes_or_no());
        self.call_vote(vote)
    }
    fn custom(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        self.allow(call, "cv.callvotecustom")?;
        let parts = split(args);
        let Some((question, options)) = parts.split_first().filter(|(_, options)| !options.is_empty()) else {
            return Err(self.text.less_than_two_options.clone());
        };
        let mut choices: Vec<Choice> = Vec::new();
        for option in options {
            let (command, detail) = parse(option).ok_or_else(|| format!("Invalid format: {option}"))?;
            let choice = Choice::new(command, detail);
            if choices.iter().any(|c| c.is(&choice.command)) {
                return Err(self.text.duplicate_command.clone());
            }
            choices.push(choice);
        }
        let vote = self.ask(call, Kind::Custom, &self.text.asked_custom, question, choices);
        self.call_vote(vote)
    }
    fn friendly_fire(&mut self, call: &CommandCall) -> Answer {
        let (config, text) = (&self.config, &self.text);
        self.module(call, config.enable_ff, &text.vote_f_f_disabled, "cv.callvoteff", config.max_wait_ff)?;
        let enable = !server::friendly_fire();
        let question = if enable { &text.asked_to_enable_ff } else { &text.asked_to_disable_ff };
        let vote = self.ask(call, Kind::Ff { enable }, question, "", self.yes_or_no());
        self.call_vote(vote)
    }
    fn kick(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        let (config, text) = (&self.config, &self.text);
        self.module(call, config.enable_kick, &text.vote_kick_disabled, "cv.callvotekick", config.max_wait_kick)?;
        let offender = self.offender(args, "callvote Kick [player] [reason]")?;
        let vote = self.ask(call, Kind::Kick(offender), &text.asked_to_kick, "", self.yes_or_no());
        self.call_vote(vote)
    }
    fn kill(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        let (config, text) = (&self.config, &self.text);
        self.module(call, config.enable_kill, &text.vote_kill_disabled, "cv.callvotekill", config.max_wait_kill)?;
        let offender = self.offender(args, "callvote Kill [player] [reason]")?;
        let vote = self.ask(call, Kind::Kill(offender), &text.asked_to_kill, "", self.yes_or_no());
        self.call_vote(vote)
    }
    fn nuke(&mut self, call: &CommandCall) -> Answer {
        let (config, text) = (&self.config, &self.text);
        self.module(call, config.enable_nuke, &text.vote_nuke_disabled, "cv.callvotenuke", config.max_wait_nuke)?;
        let vote = self.ask(call, Kind::Nuke, &text.asked_to_nuke, "", self.yes_or_no());
        self.call_vote(vote)
    }
    fn respawn_wave(&mut self, call: &CommandCall) -> Answer {
        let (config, text) = (&self.config, &self.text);
        let (enabled, wait) = (config.enable_respawn_wave, config.max_wait_respawn_wave);
        self.module(call, enabled, &text.vote_respawn_wave_disabled, "cv.callvoterespawnwave", wait)?;
        let choices = vec![
            Choice::new(&text.command_no, &text.detail_no),
            Choice::new(&text.command_mobile_task_force, &text.detail_mtf),
            Choice::new(&text.command_chaos_insurgency, &text.detail_ci),
        ];
        let vote = self.ask(call, Kind::RespawnWave, &text.asked_to_respawn, "", choices);
        self.call_vote(vote)
    }
    fn restart_round(&mut self, call: &CommandCall) -> Answer {
        let (config, text) = (&self.config, &self.text);
        let (enabled, wait) = (config.enable_round_restart, config.max_wait_restart_round);
        self.module(call, enabled, &text.vote_restart_round_disabled, "cv.callvoterestartround", wait)?;
        let vote = self.ask(call, Kind::RestartRound, &text.asked_to_restart, "", self.yes_or_no());
        self.call_vote(vote)
    }

    /// What `.yes` and the other options turn into.
    fn vote(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        let Some(vote) = &mut self.current else { return Err(self.text.no_vote_in_progress.clone()) };
        let Some(player) = call.player.filter(|p| vote.voters.contains_key(p)) else {
            return Err(self.text.no_permission.clone());
        };
        let Some(option) = args.first() else { return Err(self.text.wrong_syntax.clone()) };
        let choice = vote.find(option).ok_or_else(|| fill(&self.text.no_option_available, &[("Option", option)]))?;
        if !vote.choose(player, choice) {
            return Err(self.text.already_voted.clone());
        }
        Ok(fill(&self.text.vote_accepted, &[("Option", &vote.choices[choice].detail)]))
    }
    fn rig(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        self.allow(call, "cv.superadmin+")?;
        let Some(vote) = &mut self.current else { return Err(self.text.no_vote_in_progress.clone()) };
        let Some(option) = args.first() else { return Err(self.text.wrong_syntax.clone()) };
        let votes: i32 = match args.get(1) {
            Some(votes) => votes.parse().map_err(|_| self.text.invalid_argument.clone())?,
            None => 1,
        };
        let choice = vote.find(option).ok_or_else(|| fill(&self.text.no_option_available, &[("Option", option)]))?;
        let choice = &mut vote.choices[choice];
        choice.votes = choice.votes.saturating_add(votes).max(0);
        let plural = if args.len() > 1 { "s" } else { "" };
        Ok(format!("Rigged {votes} vote{plural} for {}!", choice.detail))
    }
    /// Without an argument the vote counts with what it has, with any it goes away.
    fn stop_vote(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        if self.current.is_none() {
            return Err(self.text.no_vote_in_progress.clone());
        }
        self.allow(call, "cv.stopvote")?;
        if args.is_empty() {
            self.finish();
        } else {
            self.stop();
            self.start_next();
        }
        Ok(self.text.vote_stoped.clone())
    }

    fn queue(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        if !self.config.enable_queue {
            return Err(self.text.queue_disabled.clone());
        }
        let command = args.first().map(|a| a.to_lowercase()).unwrap_or_default();
        if !matches!(command.as_str(), "" | "check" | "chk") {
            self.allow(call, "cv.managequeue")?;
        }
        let what = args.get(1).ok_or_else(|| self.text.invalid_argument.clone());
        let before = self.queue.len();
        match command.as_str() {
            "clear" | "clq" => {
                self.queue.clear();
                return Ok(self.text.queue_cleared.clone());
            }
            "pause" | "p" => {
                self.paused = !self.paused;
                self.start_next();
                return Ok(if self.paused { &self.text.queue_paused } else { &self.text.queue_resumed }.clone());
            }
            "removeplayer" | "rplayer" | "rp" => {
                let what = what?;
                let players = Player::select(what);
                let is = |v: &Vote| {
                    v.caller.is_some_and(|c| players.contains(&c)) || v.caller_name.eq_ignore_ascii_case(what)
                };
                self.queue.retain(|v| !is(v));
                if self.queue.len() == before {
                    return Err(fill(&self.text.player_not_found, &[("Player", what)]));
                }
            }
            "removetype" | "rtype" | "rt" => {
                let what = what?;
                self.queue.retain(|v| !v.kind.name().eq_ignore_ascii_case(what));
                if self.queue.len() == before {
                    return Err(fill(&self.text.type_not_found, &[("Type", what)]));
                }
            }
            "removeindex" | "rid" | "rd" | "ri" => {
                let index: usize = what?.parse().map_err(|_| self.text.invalid_argument.clone())?;
                self.queue.remove(index);
            }
            _ if self.queue.is_empty() => return Err(self.text.no_vote_in_queue.clone()),
            _ => {
                let line =
                    |(i, v): (usize, &Vote)| format!("\nVote {i} ----- Type {} ----- {}\n", v.kind.name(), v.question);
                return Ok(self.queue.iter().enumerate().map(line).collect());
            }
        }
        Ok(fill(&self.text.removed_from_queue, &[("Number", &(before - self.queue.len()).to_string())]))
    }

    fn translation(&mut self, call: &CommandCall, args: &[String]) -> Answer {
        self.allow(call, "cv.translation")?;
        if let Some(name) = args.first() {
            let language = translation::language(name).ok_or_else(|| self.text.invalid_argument.clone())?;
            return self.change_language(language);
        }
        let (address, caller) = (server::ip_address(), call.player);
        task::spawn(
            move || web::country(&address),
            move |p: &mut Self, country| {
                let country = country.unwrap_or_else(|e| {
                    error!("Could not look up the country of the server: {e}");
                    "en".into()
                });
                let answer = p.change_language(translation::language(&country).unwrap_or("english"));
                let (text, color) = answer.map_or_else(|e| (e, "red"), |text| (text, "green"));
                match caller {
                    Some(player) => player.console_message(&text, color),
                    None => info!("{text}"),
                }
            },
        );
        Ok("Please wait and check your console in a few seconds.".into())
    }
    fn change_language(&mut self, language: &str) -> Answer {
        // Their options have names of the old language.
        if self.current.is_some() || !self.queue.is_empty() {
            return Err(self.text.vote_in_progress.clone());
        }
        self.text = Translation::change(&self.folder, language).map_err(|e| {
            error!("Could not change the translation: {e}");
            "Something went wrong. Please check the server console.".to_owned()
        })?;
        self.show_menu();
        Ok(self.text.translation_changed.clone())
    }

    fn allow(&self, call: &CommandCall, permission: &str) -> std::result::Result<(), String> {
        if call.has_permission(permission) {
            Ok(())
        } else {
            Err(self.text.no_permission.clone())
        }
    }
    /// Whether this kind of vote is turned on, and the sender may call it by now.
    fn module(
        &self,
        call: &CommandCall,
        enabled: bool,
        disabled: &str,
        permission: &str,
        wait: f32,
    ) -> std::result::Result<(), String> {
        if !enabled {
            return Err(disabled.into());
        }
        self.allow(call, permission)?;
        let left = f64::from(wait) - round::duration();
        if left > 0. && !call.has_permission("cv.bypass") {
            return Err(fill(&self.text.wait_to_vote, &[("Timer", &format!("{:.0}", left.ceil()))]));
        }
        Ok(())
    }
    fn yes_or_no(&self) -> Vec<Choice> {
        let text = &self.text;
        vec![Choice::new(&text.command_yes, &text.detail_yes), Choice::new(&text.command_no, &text.detail_no)]
    }
    /// Reads the name, or a part of it, and the reason.
    fn offender(&self, args: &[String], usage: &str) -> std::result::Result<Offender, String> {
        let (name, reason) = args.split_first().ok_or(usage)?;
        if reason.is_empty() {
            return Err(self.text.pass_reason.clone());
        }
        let wanted = name.to_lowercase();
        let mut found: Vec<(Player, String)> = Player::all().into_iter().map(|p| (p, p.nickname())).collect();
        found.retain(|(_, n)| n.to_lowercase().contains(&wanted));
        if found.iter().any(|(_, n)| n.to_lowercase() == wanted) {
            found.retain(|(_, n)| n.to_lowercase() == wanted);
        }
        if found.len() > 1 {
            return Err(fill(&self.text.players_with_same_name, &[("Player", name)]));
        }
        let (player, nickname) = found.pop().ok_or_else(|| fill(&self.text.player_not_found, &[("Player", name)]))?;
        if player.has_permission("cv.untouchable") {
            return Err("Player is Untouchable! :trollface:".into());
        }
        Ok(Offender { player, name: nickname, reason: reason.join(" ") })
    }
    fn ask(&self, call: &CommandCall, kind: Kind, question: &str, custom: &str, choices: Vec<Choice>) -> Vote {
        let ask = |name: fn(Option<Player>) -> String| {
            let offender = kind.offender();
            let values = [
                ("Player", &*name(call.player)),
                ("Offender", &offender.map(|o| name(Some(o.player))).unwrap_or_default()),
                ("Reason", offender.map_or("", |o| &o.reason)),
                ("Custom", custom),
            ];
            fill(question, &values)
        };
        Vote {
            caller: call.player,
            caller_name: name(call.player),
            question: ask(name),
            public: (public_name(call.player), ask(public_name)),
            kind,
            choices,
            voters: HashMap::new(),
            message: String::new(),
            elapsed: 0.,
            timer: None,
        }
    }
}

fn name(player: Option<Player>) -> String {
    player.map_or_else(|| "Dedicated Server".into(), Player::nickname)
}
/// The name for Discord.
fn public_name(player: Option<Player>) -> String {
    if player.is_some_and(Player::do_not_track) {
        "Do Not Track".into()
    } else {
        name(player)
    }
}

/// Puts words between quotes or parentheses back together.
fn split(args: &[String]) -> Vec<String> {
    let count = |text: &str, sign: char| text.matches(sign).count() as i32;
    let (mut parts, mut open) = (Vec::new(), Vec::new());
    let (mut quoted, mut depth) = (false, 0);
    for arg in args {
        if quoted || open.is_empty() && arg.starts_with('"') {
            quoted ^= count(arg, '"') % 2 == 1;
        } else {
            depth += count(arg, '(') - count(arg, ')');
        }
        open.push(arg.trim_matches('"'));
        if !quoted && depth <= 0 {
            parts.push(open.join(" ").trim().to_owned());
            open.clear();
            depth = 0;
        }
    }
    parts
}
/// Reads an option like `command(detail)`.
fn parse(option: &str) -> Option<(&str, &str)> {
    let (command, detail) = option.strip_suffix(')')?.split_once('(')?;
    let is_word = !command.is_empty() && command.chars().all(|c| c.is_alphanumeric() || c == '_');
    (is_word && !detail.is_empty()).then_some((command, detail))
}

#[test]
fn custom_votes_are_read_like_they_are_written() {
    let read = |line: &str| split(&line.split_whitespace().map(String::from).collect::<Vec<_>>());
    let line = "\"<color=#D681DE>What now?</color>\" one(<color=red>the first</color>) two(second)";
    assert_eq!(read(line), ["<color=#D681DE>What now?</color>", "one(<color=red>the first</color>)", "two(second)"]);
    assert_eq!(read("\"Pizza (or not) now\" a(b)"), ["Pizza (or not) now", "a(b)"]);
    assert_eq!(read("Question a(b) c(d)"), ["Question", "a(b)", "c(d)"]);
    assert_eq!(read("\" spaces \" a(b)"), ["spaces", "a(b)"]);
    assert_eq!(read("\"never closed a(b)"), Vec::<String>::new());
    assert_eq!(parse("one(<color=red>the first</color>)"), Some(("one", "<color=red>the first</color>")));
    assert_eq!(parse("são_1(x (y))"), Some(("são_1", "x (y)")));
    for wrong in ["one", "one()", "(x)", "o-ne(x)", "one(x", "one(x)y"] {
        assert_eq!(parse(wrong), None, "{wrong}");
    }
}
