//! One vote: its options and who chose what.
use sl_plugin::prelude::*;
use std::collections::HashMap;
use timer::Timer;

/// The commands every player has. An option with such a name gets `cv` before it.
const TAKEN: &str = "audiopooldebug audiopoolingdebug contact echo globaltag gtag gtg gt groups hello help hidetag \
    htag ht isrust noop showtag tag stag st sh srvcfg overwatch ovr ow callvote cv";

/// What a vote is about.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Binary,
    Ff { enable: bool },
    Kick(Offender),
    Kill(Offender),
    Nuke,
    RespawnWave,
    RestartRound,
    Custom,
}
impl Kind {
    /// The name in the queue.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Binary => "Binary",
            Self::Ff { .. } => "Ff",
            Self::Kick(_) => "Kick",
            Self::Kill(_) => "Kill",
            Self::Nuke => "Nuke",
            Self::RespawnWave => "RespawnWave",
            Self::RestartRound => "RestartRound",
            Self::Custom => "Custom",
        }
    }
    pub fn offender(&self) -> Option<&Offender> {
        match self {
            Self::Kick(offender) | Self::Kill(offender) => Some(offender),
            _ => None,
        }
    }
}

/// Whom a vote wants to get rid of. The name is from when it was called, since they can leave.
#[derive(Clone, Debug, PartialEq)]
pub struct Offender {
    pub player: Player,
    pub name: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    /// What players type, without the dot.
    pub command: String,
    pub detail: String,
    pub votes: i32,
}
impl Choice {
    pub fn new(command: &str, detail: &str) -> Self {
        let taken = TAKEN.split(' ').any(|t| t.eq_ignore_ascii_case(command));
        let command = if taken { format!("cv{command}") } else { command.into() };
        Self { command, detail: detail.into(), votes: 0 }
    }
    pub fn is(&self, command: &str) -> bool {
        self.command.to_lowercase() == command.to_lowercase()
    }
}

pub struct Vote {
    pub kind: Kind,
    /// `None` for the server console.
    pub caller: Option<Player>,
    pub caller_name: String,
    pub question: String,
    /// The name and the question for Discord, without the names of players who asked not to be
    /// tracked.
    pub public: (String, String),
    pub choices: Vec<Choice>,
    /// Who was there when the vote started, with their choice.
    pub voters: HashMap<Player, Option<usize>>,
    /// The question and the options, as they are on the screen.
    pub message: String,
    /// Seconds since the counting started.
    pub elapsed: f32,
    pub timer: Option<Timer>,
}
impl Vote {
    pub fn find(&self, command: &str) -> Option<usize> {
        self.choices.iter().position(|c| c.is(command))
    }
    /// False if the player already chose this.
    pub fn choose(&mut self, player: Player, choice: usize) -> bool {
        let Some(mine) = self.voters.get_mut(&player).filter(|v| **v != Some(choice)) else { return false };
        if let Some(old) = mine.replace(choice) {
            self.choices[old].votes = (self.choices[old].votes - 1).max(0);
        }
        self.choices[choice].votes += 1;
        true
    }
    pub fn votes(&self, choice: usize) -> i32 {
        self.choices[choice].votes
    }
    /// How many of everybody who may vote chose this.
    pub fn percent(&self, choice: usize) -> u32 {
        let all = self.voters.len().max(1) as i64;
        (i64::from(self.votes(choice)) * 100 / all) as u32
    }
}
