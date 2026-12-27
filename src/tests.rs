//! Votes on a server that only knows what each test tells it.
use super::*;
use crate::vote::Offender;
use sl_plugin::abi::id;
use sl_plugin::host::{lend, Caller};
use std::collections::HashSet;

const ANN: Player = Player(1);
const BOB: Player = Player(2);
const BOBBY: Player = Player(3);
const DAN: Player = Player(4);

/// A server with four players and one plugin.
struct Server {
    plugin: Option<Callvote>,
    answers: HashMap<(u32, Vec<u8>), Vec<u8>>,
    changes: Vec<(u32, Vec<u8>)>,
}
impl Server {
    fn new(change: impl FnOnce(&mut Config)) -> Self {
        let mut config = Config::default();
        change(&mut config);
        let folder =
            std::env::temp_dir().join(format!("callvote-{}-{:?}", std::process::id(), std::thread::current().id()));
        let text = Translation::change(&folder, "english").unwrap();
        let plugin = Some(Callvote::new(config, text, folder));
        let mut server = Self { plugin, answers: HashMap::new(), changes: Vec::new() };
        server.answer("server::players()Vec<Player>", (), vec![ANN, BOB, BOBBY, DAN]);
        for (player, name) in [(ANN, "Ann"), (BOB, "Bob"), (BOBBY, "Bobby"), (DAN, "Dan the Man")] {
            server.answer("Player.nickname()String", (player.0, ()), name);
            server.answer("Player.is_verified()bool", (player.0, ()), true);
        }
        server.answer("round::is_started()bool", (), true);
        server
    }
    /// One where Ann may call everything.
    fn open(change: impl FnOnce(&mut Config)) -> Self {
        let mut server = Self::new(change);
        for permission in ["kick", "kill", "nuke", "respawnwave", "restartround", "ff", "custom"] {
            server.permit(ANN, &format!("cv.callvote{permission}"));
        }
        server
    }
    fn answer(&mut self, call: &str, args: impl Serialize, value: impl Serialize) {
        let key = (id(call), postcard::to_stdvec(&args).unwrap());
        self.answers.insert(key, postcard::to_stdvec(&value).unwrap());
    }
    fn permit(&mut self, player: Player, permission: &str) {
        self.answer("Player.has_permission(&str,)bool", (player.0, (permission,)), true);
    }
    /// Does something as the plugin, on the thread of the server.
    fn with<T>(&mut self, f: impl FnOnce(&mut Callvote) -> T) -> T {
        self.changes.clear();
        let mut plugin = self.plugin.take().unwrap();
        let result = lend(self, || f(&mut plugin));
        self.plugin = Some(plugin);
        result
    }
    fn say(&mut self, player: Option<Player>, line: &str) -> Result<String, String> {
        let args = line.split_whitespace().map(String::from).collect();
        let call = CommandCall { player, args, name: "callvote".into(), ..Default::default() };
        self.with(|p| p.command(&call))
    }
    fn ann(&mut self, line: &str) -> Result<String, String> {
        self.say(Some(ANN), line)
    }
    fn console(&mut self, line: &str) -> Result<String, String> {
        self.say(None, line)
    }
    /// Types something like `.yes` in the console of the game.
    fn dot(&mut self, player: Player, name: &str) -> Result<String, String> {
        let origin = CommandOrigin::ClientConsole;
        let mut e = CommandExecuting { player: Some(player), origin, name: name.into(), args: vec![], allowed: true };
        self.with(|p| p.typed(&mut e));
        if e.name != "callvote" {
            return Err("Command not found.".into());
        }
        let call = CommandCall { player: Some(player), origin, name: e.name, args: e.args };
        self.with(|p| p.command(&call))
    }
    fn press(&mut self, player: Player, id: i32) {
        self.with(|p| p.pressed(&mut PlayerChangedSetting { player, id, answer: SettingAnswer::Keybind(true) }));
    }
    fn did(&self, call: &str) -> bool {
        self.changes.iter().any(|c| c.0 == id(call))
    }
    fn arguments<T: serde::de::DeserializeOwned>(&self, call: &str) -> T {
        postcard::from_bytes(&self.changes.iter().find(|c| c.0 == id(call)).unwrap().1).unwrap()
    }
    /// The last text on the screens, and for how long.
    fn screen(&self) -> (String, u16) {
        let calls = self.changes.iter().filter(|c| c.0 == id(BROADCAST));
        let all: HashSet<(String, u16)> = calls
            .map(|c| postcard::from_bytes::<(u32, (String, u16, bool))>(&c.1).unwrap().1)
            .map(|(text, seconds, _)| (text, seconds))
            .collect();
        assert_eq!(all.len(), 1, "everybody sees the same: {all:?}");
        all.into_iter().next().unwrap()
    }
    fn current(&self) -> Option<&Vote> {
        self.plugin.as_ref().unwrap().current.as_ref()
    }
    fn queued(&self) -> Vec<&'static str> {
        self.plugin.as_ref().unwrap().queue.iter().map(|v| v.kind.name()).collect()
    }
    /// Ends the vote like the time does, and returns the message.
    fn finish(&mut self) -> String {
        self.with(Callvote::finish);
        self.screen().0
    }
    /// The results are gone from the screen.
    fn rest(&mut self) {
        self.with(|p| {
            p.rest = None;
            p.start_next()
        });
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        if let Some(plugin) = &self.plugin {
            let _ = std::fs::remove_dir_all(&plugin.folder);
        }
    }
}
impl Caller for Server {
    fn call(&mut self, call: u32, args: &[u8], out: &mut Vec<u8>) -> bool {
        match sl_plugin::api::is_change(call) {
            Some(true) => self.changes.push((call, args.into())),
            Some(false) => match self.answers.get(&(call, args.into())) {
                Some(answer) => out.extend(answer),
                // Zeros, which are false, None, an empty list or the first name of an enum.
                None => out.extend([0; 32]),
            },
            None => panic!("the server has no such call"),
        }
        true
    }
}
const BROADCAST: &str = "Player.broadcast(&str,u16,bool,)";
fn started() -> Result<String, String> {
    Ok("Vote has been started!".into())
}
fn queued() -> Result<String, String> {
    Ok("<color=#EDF193>Vote Enqueued.</color>".into())
}
fn no_permission() -> Result<String, String> {
    Err("You do not have permission to run this command!".into())
}
fn no_vote() -> Result<String, String> {
    Err("There is no vote in progress.".into())
}

#[test]
fn players_vote_and_change_their_minds() {
    let mut s = Server::open(|_| ());
    assert_eq!(s.dot(BOB, "yes"), Err("Command not found.".into()));
    assert_eq!(s.ann("vote yes"), no_vote());
    assert_eq!(s.ann("binary Pizza?"), started());
    let (text, seconds) = s.screen();
    assert_eq!(seconds, 5);
    assert_eq!(
        text,
        "<size=30>Ann <color=#EEDC8A>asks</color>: Pizza? \n <color=#bce3a3>Press ~ and type</color> or \
         <color=#939383>Set the keybind in Server-specific!</color>\n|  .yes = <color=green>YES</color>   |  \
         .no = <color=red>NO</color>  |</size>"
    );
    assert_eq!(s.dot(BOB, "YES"), Ok("You voted <color=green>YES</color>.".into()));
    assert_eq!(s.dot(BOB, "yes"), Err("You've already voted.".into()));
    assert_eq!(s.dot(ANN, "yes"), Ok("You voted <color=green>YES</color>.".into()));
    assert_eq!(s.dot(ANN, "no"), Ok("You voted <color=red>NO</color>.".into()));
    assert_eq!(s.ann("vote maybe"), Err("Vote does not have the option maybe.".into()));
    assert_eq!(s.dot(ANN, "help"), Err("Command not found.".into()), "the game answers that");
    // Whoever came later, and the server console.
    assert_eq!(s.dot(Player(9), "yes"), no_permission());
    assert_eq!(s.console("vote yes"), no_permission());

    s.with(Callvote::refresh);
    let (text, seconds) = s.screen();
    assert!(text.ends_with(" <color=green>YES</color> (1)  <color=red>NO</color> (1) </size>"), "{text}");
    assert_eq!(seconds, 1);
    let results = "Final results:\n <color=green>YES</color> (1)  <color=red>NO</color> (1) ";
    assert_eq!(s.finish(), format!("<size=34>{results}</size>"));
    assert_eq!(s.screen().1, 5);
    assert!(s.current().is_none());
    assert_eq!(s.dot(BOB, "no"), Err("Command not found.".into()));
}

#[test]
fn a_vote_lasts_as_long_as_the_config_says() {
    for (interval, refreshes, clears) in [(1., 31, false), (0.5, 61, true), (2., 16, false)] {
        let mut s = Server::open(|c| c.refresh_interval = interval);
        s.ann("binary Pizza?").unwrap();
        let mut count = 0;
        while s.current().is_some() {
            s.with(Callvote::refresh);
            count += 1;
            if s.current().is_some() {
                let (_, (_, seconds, clear)) = s.arguments::<(u32, (String, u16, bool))>(BROADCAST);
                assert_eq!((f32::from(seconds), clear), (interval.max(1.), clears));
            }
        }
        assert_eq!(count, refreshes + 1, "every {interval} seconds");
    }
}

#[test]
fn keybinds_vote_too() {
    let mut s = Server::open(|_| ());
    s.press(BOB, 888);
    s.ann("respawnwave").unwrap();
    for (player, key) in [(ANN, 890), (BOB, 891), (BOBBY, 889), (DAN, 888), (Player(9), 890)] {
        s.press(player, key);
    }
    let votes: Vec<i32> = s.current().unwrap().choices.iter().map(|c| c.votes).collect();
    assert_eq!(votes, [1, 1, 1], "a wave has no option yes");

    let ids = |s: &mut Server| {
        s.with(|p| p.show_menu());
        if !s.did("settings::define(Vec<Setting>,)") {
            return vec![];
        }
        let (menu,) = s.arguments::<(Vec<Setting>,)>("settings::define(Vec<Setting>,)");
        menu.iter().map(|m| (m.id, m.label.clone(), m.kind.clone())).collect::<Vec<_>>()
    };
    let menu = ids(&mut s);
    assert_eq!(menu[0], (887, "Callvote".into(), SettingKind::Header));
    assert_eq!(menu[1], (888, "Vote <color=green>YES</color>!".into(), SettingKind::Keybind { key: 'y' as i32 }));
    assert_eq!(menu.iter().map(|m| m.0).collect::<Vec<_>>(), [887, 888, 889, 890, 891]);
    assert_eq!(ids(&mut Server::new(|c| c.enable_respawn_wave = false)).len(), 3);
    let mut off = Server::open(|c| c.enable_s_s_menu = false);
    assert!(ids(&mut off).is_empty());
    off.ann("binary Pizza?").unwrap();
    off.press(BOB, 888);
    assert_eq!(off.current().unwrap().votes(0), 0);
}

#[test]
fn percents_are_of_everybody_who_may_vote() {
    let mut s = Server::open(|_| ());
    s.ann("nuke").unwrap();
    let vote = s.plugin.as_mut().unwrap().current.as_mut().unwrap();
    assert_eq!(vote.percent(0), 0);
    assert!(vote.choose(ANN, 0) && vote.choose(BOB, 0) && vote.choose(DAN, 1));
    assert_eq!((vote.percent(0), vote.percent(1)), (50, 25));
    vote.voters.remove(&BOBBY);
    assert_eq!((vote.percent(0), vote.percent(1)), (66, 33));
    vote.voters.clear();
    vote.choices[0].votes = 0;
    assert_eq!(vote.percent(0), 0);
}

#[test]
fn thresholds_decide() {
    // One of four is 25 percent.
    let mut s = Server::open(|_| ());
    s.ann("nuke").unwrap();
    s.dot(ANN, "yes").unwrap();
    let text = s.finish();
    assert!(text.contains("Only 25% voted <color=green>YES</color>. 30% was required to nuke the facility."), "{text}");
    assert!(!s.did("warhead::detonate()"));

    let mut s = Server::open(|c| c.threshold_nuke = 25);
    s.ann("nuke").unwrap();
    s.dot(ANN, "yes").unwrap();
    let text = s.finish();
    assert!(text.contains("25% voted <color=green>YES</color>.. Nuking the facility..."), "{text}");
    assert!(s.did("warhead::detonate()"));

    // As many against it, or nobody at all.
    let mut s = Server::open(|c| c.threshold_nuke = 0);
    s.ann("nuke").unwrap();
    s.finish();
    assert!(!s.did("warhead::detonate()"));
    s.rest();
    s.ann("nuke").unwrap();
    s.dot(ANN, "yes").unwrap();
    s.dot(BOB, "no").unwrap();
    s.finish();
    assert!(!s.did("warhead::detonate()"));
}

#[test]
fn kicks_and_kills_need_a_player_and_a_reason() {
    let mut s = Server::open(|_| ());
    assert_eq!(s.ann("kick"), Err("callvote Kick [player] [reason]".into()));
    assert_eq!(s.ann("kill"), Err("callvote Kill [player] [reason]".into()));
    assert_eq!(s.ann("kick bob"), Err("You need to pass a reason!".into()));
    assert_eq!(s.ann("kick zoe spam"), Err("Did not find any players with the name or partial name of zoe".into()));
    assert!(s.ann("kick bo spam").unwrap_err().starts_with("Multiple players have a name or partial name of bo."));
    s.permit(DAN, "cv.untouchable");
    assert_eq!(s.ann("kick dan spam"), Err("Player is Untouchable! :trollface:".into()));
    assert!(s.current().is_none());

    // A whole name wins over a longer one.
    assert_eq!(s.ann("kick BOB too loud"), started());
    let offender = Offender { player: BOB, name: "Bob".into(), reason: "too loud".into() };
    assert_eq!(s.current().unwrap().kind, Kind::Kick(offender));
    assert_eq!(s.current().unwrap().question, "Ann <color=#EEDC8A>asks</color>: Kick Bob for too loud?");
    s.dot(ANN, "yes").unwrap();
    s.dot(DAN, "yes").unwrap();
    assert!(s.finish().contains("Bob was kicked for too loud."));
    assert_eq!(s.arguments::<(u32, (String,))>("Player.kick(&str,)"), (BOB.0, ("too loud".into(),)));

    s.rest();
    assert_eq!(s.console("kill bobb camping"), started());
    assert_eq!(s.current().unwrap().question, "Dedicated Server <color=#EEDC8A>asks</color>: Kill Bobby for camping?");
    s.plugin.as_mut().unwrap().config.threshold_kill = 80;
    s.dot(ANN, "yes").unwrap();
    assert!(s.finish().contains("80% was required to kill Bobby") && !s.did("Player.kill(&str,)"));
    s.rest();
    s.ann("kill bobby camping").unwrap();
    s.console("rig yes 4").unwrap();
    s.finish();
    assert_eq!(s.arguments::<(u32, (String,))>("Player.kill(&str,)"), (BOBBY.0, ("camping".into(),)));
}

#[test]
fn friendly_fire_changes_for_one_round() {
    let mut s = Server::open(|_| ());
    s.ann("ff").unwrap();
    assert!(s.current().unwrap().question.ends_with("Enable Friendly Fire for the current round?"));
    assert!(s.finish().contains("30% was required to enable Friendly Fire."));
    s.rest();
    s.ann("friendlyfire").unwrap();
    s.console("rig yes 3").unwrap();
    assert!(s.finish().contains("75% voted <color=green>YES</color>. Enabling Friendly Fire.."));
    assert_eq!(s.arguments::<(bool,)>("server::set_friendly_fire(bool,)"), (true,));

    s.answer("server::friendly_fire()bool", (), true);
    s.rest();
    s.ann("ff").unwrap();
    assert!(s.current().unwrap().question.ends_with("Disable Friendly Fire for the current round?"));
    s.console("rig yes 3").unwrap();
    assert!(s.finish().contains("Disabling Friendly Fire.."));
    assert_eq!(s.arguments::<(bool,)>("server::set_friendly_fire(bool,)"), (false,));
    // Back to how the server started it.
    s.with(Callvote::forget_round);
    assert_eq!(s.arguments::<(bool,)>("server::set_friendly_fire(bool,)"), (false,));
    s.with(Callvote::forget_round);
    assert!(s.changes.is_empty());
}

#[test]
fn waves_and_restarts() {
    let mut s = Server::open(|_| ());
    let wave = |s: &mut Server, mtf: &str, ci: &str| {
        s.rest();
        s.ann("respawnwave").unwrap();
        s.console(&format!("rig mtf {mtf}")).unwrap();
        s.console(&format!("rig ci {ci}")).unwrap();
        let text = s.finish();
        (text, s.did(WAVE).then(|| s.arguments::<(WaveKind,)>(WAVE).0))
    };
    const WAVE: &str = "respawn::spawn(WaveKind,)";
    let (text, spawned) = wave(&mut s, "2", "0");
    assert!(text.contains("50% voted <color=blue>MTF</color>. Forcing the reappearing of MTF.."), "{text}");
    assert_eq!(spawned, Some(WaveKind::Ntf));
    // Both have enough, so the one with more votes comes.
    assert_eq!(wave(&mut s, "2", "3").1, Some(WaveKind::Chaos));
    let (text, spawned) = wave(&mut s, "1", "1");
    assert!(text.contains("0% voted <color=red>NO</color>. 30% was required to respawn the next wave."), "{text}");
    assert_eq!(spawned, None);

    let restart = |s: &mut Server| {
        s.rest();
        s.ann("restartround").unwrap();
        s.console("rig yes 4").unwrap();
        assert!(s.finish().contains("100% voted <color=green>YES</color>.. Restarting the round..."));
    };
    restart(&mut s);
    assert!(s.did("round::end()") && !s.did("round::restart()"));
    s.answer("round::is_started()bool", (), false);
    restart(&mut s);
    assert!(s.did("round::restart()") && !s.did("round::end()"));
}

#[test]
fn custom_votes_have_their_own_commands() {
    let mut s = Server::open(|_| ());
    assert_eq!(s.ann("custom"), Err("You cannot create a custom vote without 2 options!".into()));
    assert_eq!(s.ann("custom What"), Err("You cannot create a custom vote without 2 options!".into()));
    assert_eq!(s.ann("custom What a(b) c"), Err("Invalid format: c".into()));
    let twice = "It's not possible to create a custom command with the same name!";
    assert_eq!(s.ann("custom What a(b) A(c)"), Err(twice.into()));
    assert_eq!(s.ann("cUsToM \"What do we eat?\" pizza(a big pizza) help(nothing)"), started());
    let vote = s.current().unwrap();
    assert_eq!(vote.question, "Ann <color=#EEDC8A>asks</color>: What do we eat?");
    assert!(vote.message.contains(".pizza = a big pizza") && vote.message.contains(".cvhelp = nothing"));
    assert_eq!(s.dot(BOB, "pizza"), Ok("You voted a big pizza.".into()));
    assert_eq!(s.dot(ANN, "help"), Err("Command not found.".into()));
    assert_eq!(s.dot(ANN, "cvhelp"), Ok("You voted nothing.".into()));
    assert!(s.finish().contains("Final results:\n a big pizza (1)  nothing (1) "));
}

#[test]
fn the_queue_goes_on_after_the_results() {
    let mut s = Server::open(|c| c.queue_size = 3);
    assert_eq!(s.ann("queue"), Err("There's no vote in the queue.".into()));
    assert_eq!(s.ann("binary one"), started());
    assert_eq!(s.ann("binary two"), queued());
    assert_eq!(s.ann("nuke"), queued());
    assert_eq!(s.console("binary three"), queued());
    assert_eq!(s.ann("binary four"), Err("<color=red>Queue is full.</color>".into()));
    let list = s.say(Some(BOB), "queue check").unwrap();
    assert!(list.starts_with("\nVote 0 ----- Type Binary ----- Ann <color=#EEDC8A>asks</color>: two\n"), "{list}");
    assert!(list.contains("\nVote 1 ----- Type Nuke ----- Ann"));

    s.finish();
    assert!(s.current().is_none(), "the results are still on the screen");
    s.rest();
    assert!(s.current().unwrap().question.ends_with("two") && s.queued().len() == 2);

    // Only some may change the queue.
    for command in ["clear", "pause", "removeplayer Ann", "removetype nuke", "removeindex 0"] {
        assert_eq!(s.ann(&format!("queue {command}")), no_permission());
    }
    s.permit(ANN, "cv.managequeue");
    let removed = |n: u32| Ok(format!("Removed {n} Vote(s)"));
    assert_eq!(s.ann("queue removetype NUKE"), removed(1));
    assert!(s.ann("queue removetype nuke").unwrap_err().starts_with("Did not find any Vote with the type"));
    assert_eq!(s.ann("queue removeindex 5"), removed(0));
    assert_eq!(s.ann("queue removeindex x"), Err("Invalid argument.".into()));
    assert_eq!(s.ann("queue removeindex"), Err("Invalid argument.".into()));
    assert_eq!(s.ann("queue removeindex 0"), removed(1));
    s.ann("binary four").unwrap();
    s.console("binary five").unwrap();
    s.answer("server::select(&str,)Vec<Player>", ("1",), vec![ANN]);
    assert_eq!(s.ann("queue rp 1"), removed(1));
    assert!(s.ann("queue rp 1").unwrap_err().starts_with("Did not find any players"));
    s.ann("binary six").unwrap();
    assert_eq!(s.ann("queue removeplayer ann"), removed(1));

    assert_eq!(s.ann("queue pause"), Ok("Queue Paused".into()));
    assert_eq!(s.ann("binary seven"), Err("Callvote queue disabled.".into()));
    s.finish();
    s.rest();
    assert!(s.current().is_none() && s.queued() == ["Binary"]);
    assert_eq!(s.ann("queue pause"), Ok("Vote Queue resumed.".into()));
    assert!(s.current().unwrap().question.ends_with("five"));
    s.ann("binary eight").unwrap();
    assert_eq!(s.ann("queue clear"), Ok("Vote Queue Cleared.".into()));
    assert!(s.queued().is_empty() && s.current().is_some());
}

#[test]
fn without_a_queue_there_is_one_vote_at_a_time() {
    let mut s = Server::open(|c| c.enable_queue = false);
    assert_eq!(s.ann("queue"), Err("Callvote queue disabled.".into()));
    assert_eq!(s.ann("binary one"), started());
    assert_eq!(s.ann("binary two"), Err("A vote is currently in progress.".into()));
    s.finish();
    assert_eq!(s.ann("binary two"), started());
}

#[test]
fn everybody_has_so_many_votes_per_round() {
    let mut s = Server::open(|c| {
        c.max_amount_of_votes_per_round = 2;
        c.queue_size = 1;
    });
    s.permit(BOB, "cv.callvotecustom");
    assert_eq!(s.ann("binary one"), started());
    assert_eq!(s.ann("binary two"), queued());
    // One that was refused does not count.
    assert!(s.say(Some(BOB), "binary three").unwrap_err().contains("Queue is full"));
    s.finish();
    s.rest();
    assert_eq!(s.ann("binary four"), Err("Max amounts of votes done this round".into()));
    assert_eq!(s.say(Some(BOB), "binary four"), queued());
    s.with(|p| p.queue.clear());
    for permission in ["cv.bypass", "cv.unlimitedvotes"] {
        s.permit(ANN, permission);
        assert_eq!(s.ann("binary four"), queued());
        s.with(|p| p.queue.clear());
        s.answers
            .remove(&(id("Player.has_permission(&str,)bool"), postcard::to_stdvec(&(ANN.0, (permission,))).unwrap()));
    }
    for _ in 0..4 {
        assert_eq!(s.console("binary five"), queued());
        s.with(|p| p.queue.clear());
    }
    s.with(Callvote::forget_round);
    assert_eq!(s.ann("binary six"), started());
}

#[test]
fn votes_wait_for_the_round() {
    let mut s = Server::open(|c| {
        c.max_wait_nuke = 60.;
        c.max_wait_kick = 60.;
    });
    s.answer("round::duration()f64", (), 20.5f64);
    assert_eq!(s.ann("nuke"), Err("You should wait 40s before using this command.".into()));
    assert_eq!(s.ann("kick bob spam"), Err("You should wait 40s before using this command.".into()));
    assert_eq!(s.ann("restartround"), started());
    assert_eq!(s.console("nuke"), queued());
    s.permit(ANN, "cv.bypass");
    assert_eq!(s.ann("nuke"), queued());
    let mut s = Server::open(|c| c.max_wait_nuke = 60.);
    s.answer("round::duration()f64", (), 60f64);
    assert_eq!(s.ann("nuke"), started());
}

#[test]
fn every_command_asks_for_its_permission() {
    let commands = [
        ("binary x", "cv.callvotecustom"),
        ("custom x a(b)", "cv.callvotecustom"),
        ("kick bobby spam", "cv.callvotekick"),
        ("kill bobby spam", "cv.callvotekill"),
        ("nuke", "cv.callvotenuke"),
        ("respawnwave", "cv.callvoterespawnwave"),
        ("restartround", "cv.callvoterestartround"),
        ("ff", "cv.callvoteff"),
    ];
    for (command, permission) in commands {
        let mut s = Server::new(|_| ());
        assert_eq!(s.ann(command), no_permission(), "{command}");
        s.permit(ANN, permission);
        assert_eq!(s.ann(command), started(), "{command}");
        assert_eq!(Server::new(|_| ()).console(command), started(), "{command}");
    }
    let mut s = Server::new(|_| ());
    s.console("binary x").unwrap();
    for (command, permission) in [("rig yes", "cv.superadmin+"), ("stopvote", "cv.stopvote")] {
        assert_eq!(s.ann(command), no_permission(), "{command}");
        s.permit(ANN, permission);
        assert!(s.ann(command).is_ok(), "{command}");
    }
    assert_eq!(s.ann("translation polish"), no_permission());

    assert_eq!(s.ann(""), Err("Wrong Syntax, use ~callvote help~".into()));
    assert_eq!(s.ann("what"), Err("Wrong Syntax, use ~callvote help~".into()));
    assert!(s.ann("help").unwrap().contains("callvote kick [player] [reason]"));
}

#[test]
fn modules_can_be_turned_off() {
    let mut s = Server::open(|c| {
        c.enable_kick = false;
        c.enable_kill = false;
        c.enable_nuke = false;
        c.enable_respawn_wave = false;
        c.enable_round_restart = false;
        c.enable_ff = false;
    });
    for (command, name) in [
        ("kick bobby spam", "kick"),
        ("kill bobby spam", "kill"),
        ("nuke", "nuke"),
        ("respawnwave", "RespawnWave"),
        ("restartround", "restartround"),
        ("ff", "ff"),
    ] {
        assert_eq!(s.ann(command), Err(format!("Callvote {name} is disabled.")));
    }
    assert_eq!(s.ann("binary x"), started());
}

#[test]
fn votes_can_be_rigged_and_stopped() {
    let mut s = Server::open(|_| ());
    assert_eq!(s.console("rig yes"), no_vote());
    assert_eq!(s.console("stopvote"), no_vote());
    s.ann("nuke").unwrap();
    s.ann("restartround").unwrap();
    assert_eq!(s.console("rig"), Err("Wrong Syntax, use ~callvote help~".into()));
    assert_eq!(s.console("rig maybe"), Err("Vote does not have the option maybe.".into()));
    assert_eq!(s.console("rig yes many"), Err("Invalid argument.".into()));
    assert_eq!(s.console("rig yes"), Ok("Rigged 1 vote for <color=green>YES</color>!".into()));
    assert_eq!(s.console("rig yes 5"), Ok("Rigged 5 votes for <color=green>YES</color>!".into()));
    assert_eq!(s.current().unwrap().votes(0), 6);
    // With an argument nothing counts, and the next one starts at once.
    assert_eq!(s.console("stopvote now"), Ok("Vote stopped.".into()));
    assert!(!s.did("warhead::detonate()") && s.current().unwrap().kind == Kind::RestartRound);
    s.console("rig yes 5").unwrap();
    assert_eq!(s.console("stopvote"), Ok("Vote stopped.".into()));
    assert!(s.did("round::end()") && s.current().is_none());
}

#[test]
fn a_round_takes_its_votes_along() {
    let mut s = Server::open(|_| ());
    s.ann("kick bobby spam").unwrap();
    s.ann("nuke").unwrap();
    s.console("rig yes 3").unwrap();
    s.with(Callvote::end_round);
    assert!(s.did("Player.kick(&str,)") && s.current().is_none() && s.queued().is_empty());
    s.rest();
    s.ann("nuke").unwrap();
    s.console("rig yes 3").unwrap();
    s.console("queue pause").unwrap();
    s.with(Callvote::forget_round);
    assert!(s.changes.is_empty() && s.current().is_none());
    assert_eq!(s.ann("nuke"), started());
}

#[test]
fn discord_gets_the_results() {
    let mut s = Server::open(|_| ());
    s.ann("kick bobby \"spam\"").unwrap();
    s.dot(BOB, "yes").unwrap();
    let message = |s: &Server| web::message(&s.plugin.as_ref().unwrap().text, s.current().unwrap());
    let field = |name: &str, value: &str| serde_json::json!({ "name": name, "value": value });
    let sent = message(&s);
    assert!(sent["content"].is_null());
    assert_eq!((&sent["embeds"][0]["title"], &sent["embeds"][0]["color"]), (&"Vote Results:".into(), &255.into()));
    let fields = &sent["embeds"][0]["fields"];
    assert_eq!(fields[0], field("Player:", "Ann"));
    assert_eq!(fields[1], field("Question:", "Kick Bobby for \"spam\"?"));
    assert_eq!(fields[2], field("Votes:", " YES (1)  NO (0) "));

    // Nothing about players who do not want to be tracked, and no empty field.
    s.finish();
    s.rest();
    s.answer("Player.do_not_track()bool", (BOBBY.0, ()), true);
    s.answer("Player.do_not_track()bool", (ANN.0, ()), true);
    s.ann("kick bobby spam").unwrap();
    let sent = message(&s);
    assert_eq!(sent["embeds"][0]["fields"][0], field("Player:", "Do Not Track"));
    assert_eq!(sent["embeds"][0]["fields"][1], field("Question:", "Kick Do Not Track for spam?"));
    assert!(s.current().unwrap().question.contains("Bobby"));
    s.finish();
    s.rest();
    s.console("binary").unwrap();
    assert_eq!(message(&s)["embeds"][0]["fields"][1], field("Question:", "-"));
}

#[test]
fn messages_fit_the_screen() {
    let size = |config: fn(&mut Config), length: usize| {
        let mut s = Server::open(config);
        s.ann("binary x").unwrap();
        s.with(|p| p.show(p.current.as_ref().unwrap(), &"é".repeat(length), 1.));
        s.screen().0.split_once('>').unwrap().0.to_owned()
    };
    assert_eq!(size(|_| (), 0), "<size=52");
    assert_eq!(size(|_| (), 40), "<size=42");
    assert_eq!(size(|_| (), 4000), "<size=30");
    assert_eq!(size(|c| c.message_size = 20, 4000), "<size=20");
}

#[test]
fn every_translation_loads() {
    let languages = ["english", "chinese", "french", "polish", "portuguese", "russian", "turkish"];
    let mut s = Server::new(|_| ());
    s.permit(ANN, "cv.translation");
    let folder = s.plugin.as_ref().unwrap().folder.clone();
    let mut names = HashSet::new();
    for language in languages {
        let answer = s.ann(&format!("translation {language}")).unwrap();
        assert!(names.insert(answer), "{language} says that it is another one");
        assert!(s.did("settings::define(Vec<Setting>,)"));
        let text = Translation::load(&folder).unwrap();
        assert_eq!(text.translation_changed, s.plugin.as_ref().unwrap().text.translation_changed);
        assert!(text.asked_question.contains("%Question%") && text.wait_to_vote.contains("%Timer%"));
        assert!(text.option_and_counter.contains("%VoteCounter%") && text.asked_to_kick.contains("%Offender%"));
        let options = [&text.command_yes, &text.command_no, &text.command_mobile_task_force];
        assert_eq!(options.iter().collect::<HashSet<_>>().len(), 3);
    }
    let of = |name: &str| translation::language(name);
    assert_eq!((of("BR"), of("pt"), of("Polish")), (Some("portuguese"), Some("portuguese"), Some("polish")));
    assert_eq!((of("cy"), of("ua\n"), of("xx")), (Some("turkish"), Some("russian"), None));
    assert_eq!(s.ann("translation klingon"), Err("Geçersiz argüman.".into()));

    // The options of a running vote have names of the old language.
    s.ann("ct br").unwrap();
    s.console("binary Pizza?").unwrap();
    assert_eq!(s.ann("ct en"), Err("Uma votação está atualmente em progresso".into()));
    assert!(s.dot(BOB, "sim").is_ok());

    // Own texts, with English ones for what is left out.
    std::fs::write(folder.join("translation.toml"), "command_yes = \"aye\"\nunknown = 1\n").unwrap();
    let text = Translation::load(&folder).unwrap();
    assert_eq!((text.command_yes.as_str(), text.command_no.as_str()), ("aye", "no"));
    std::fs::write(folder.join("translation.toml"), "command_yes = 5\n").unwrap();
    let error = Translation::load(&folder).err().unwrap().to_string();
    assert!(error.contains("translation.toml"), "{error}");
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(Translation::load(&folder).unwrap().command_yes, "yes");
    assert!(std::fs::read_to_string(folder.join("translation.toml")).unwrap().starts_with("# Made by"));
}

#[test]
fn the_config_starts_like_the_original() {
    let config = toml::Table::try_from(Config::default()).unwrap();
    let number = |key: &str| config[key].as_float().unwrap_or_else(|| config[key].as_integer().unwrap() as f64);
    for module in ["queue", "kick", "ff", "kill", "nuke", "respawn_wave", "round_restart", "s_s_menu"] {
        assert_eq!(config[&format!("enable_{module}")].as_bool(), Some(true), "{module}");
    }
    for kind in ["ff", "kill", "kick", "nuke", "respawn_wave", "restart_round"] {
        assert_eq!((number(&format!("max_wait_{kind}")), number(&format!("threshold_{kind}"))), (0., 30.), "{kind}");
    }
    for (key, value) in [
        ("vote_duration", 30.),
        ("max_amount_of_votes_per_round", 10.),
        ("message_size", 0.),
        ("refresh_interval", 1.),
        ("final_results_duration", 5.),
        ("queue_size", 5.),
        ("header_setting_id", 887.),
        ("yes_keybind_setting_id", 888.),
        ("no_keybind_setting_id", 889.),
        ("mtf_keybind_setting_id", 890.),
        ("ci_keybind_setting_id", 891.),
    ] {
        assert_eq!(number(key), value, "{key}");
    }
    assert_eq!(config["discord_webhook"].as_str(), Some(""));
}
