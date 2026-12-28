//! Explicit practice milestones, separate from generation history and session mood.
use clap::ValueEnum;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty { Easy, Medium, Hard }

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard];
    pub fn index(self) -> usize { self as usize }
    pub fn label(self) -> &'static str {
        match self { Self::Easy => "Easy", Self::Medium => "Medium", Self::Hard => "Hard" }
    }
    pub fn stage(self) -> &'static str {
        match self { Self::Easy => "Foundations", Self::Medium => "Patterns", Self::Hard => "Challenges" }
    }
    pub fn guidance(self) -> &'static str {
        match self {
            Self::Easy => "One direct operation and one main rule on flat data. Familiar control flow, small inputs, explicit edge behavior. Avoid interacting policies or requiring discovery of an unfamiliar algorithm. Keep scaffolding generous in Debug/Test; Build remains a stub.",
            Self::Medium => "One recognizable pattern with two interacting behaviors, such as ordering plus duplicates or parsing plus rejection. Require a little reasoning while keeping data small and the contract concise. Scaffold unfamiliar traversal machinery.",
            Self::Hard => "A focused challenge requiring an invariant, an algorithm choice, or two to three interacting rules. Less scaffolding for the core decision. Make reasoning harder, not the prose longer. Keep the requested duration: a five-minute challenge should be a subtle small implementation, not a large algorithm project.",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum SessionDifficulty {
    #[default]
    Path,
    Easy,
    Medium,
    Hard,
}
impl SessionDifficulty {
    pub fn resolve(self, progress: &Progress) -> Difficulty {
        match self {
            Self::Path => progress.recommended(), Self::Easy => Difficulty::Easy,
            Self::Medium => Difficulty::Medium, Self::Hard => Difficulty::Hard,
        }
    }
    pub fn label(self) -> &'static str {
        match self { Self::Path => "Follow path", Self::Easy => "Easy", Self::Medium => "Medium", Self::Hard => "Hard" }
    }
}

#[derive(Default)]
pub struct Milestone {
    pub completed: HashSet<String>,
    pub topics: HashSet<String>,
    pub modes: HashSet<String>,
}
impl Milestone {
    pub fn reached(&self) -> bool {
        self.completed.len() >= 6 && self.topics.len() >= 3 && self.modes.len() >= 2
    }
}

#[derive(Default)]
pub struct Progress { pub levels: [Milestone; 3] }
impl Progress {
    pub fn recommended(&self) -> Difficulty {
        Difficulty::ALL.into_iter().find(|level| !self.levels[level.index()].reached())
            .unwrap_or(Difficulty::Hard)
    }
    pub fn describe(&self) -> String {
        let mut lines = vec!["Foundations → Patterns → Challenges".to_string()];
        for level in Difficulty::ALL {
            let milestone = &self.levels[level.index()];
            lines.push(format!("{} L{} {} · {}\n  {}/6 reps · {}/3 topics · {}/2 modes",
                if milestone.reached() { "✓" } else if level == self.recommended() { "→" } else { "·" },
                level.index() + 1, level.stage(), level.label(),
                milestone.completed.len(), milestone.topics.len(), milestone.modes.len()));
        }
        lines.push("\nEach milestone: 6 distinct reps passed independently, across 3 topics and 2 modes. Replaying a rep counts once. Hints remain useful practice; they do not advance a milestone. Older unrated reps stay in history.".into());
        lines.join("\n")
    }
}
