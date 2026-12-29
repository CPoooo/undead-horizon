//! First-run tutorial: a short checklist on the player's first Infinite run.
//! Each step completes from what the player actually does.

use crate::game::{Game, Phase};
use crate::math::*;

pub struct Tutorial {
    pub step: usize,
    pub t: f32,
    pub start_pos: V2,
    pub start_kills: u32,
    pub start_level: u32,
    pub dashes: u32,
}

/// What the player is holding, so each step names one control, not three.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Device {
    Keys,
    Pad,
    Touch,
}

pub const STEPS: usize = 5;

/// (title, how) for a step. Keep `how` short: phones show it on one line.
pub fn step_text(step: usize, dev: Device) -> (&'static str, &'static str) {
    use Device::*;
    match (step, dev) {
        (0, Keys) => ("Move", "Use W A S D or the arrow keys"),
        (0, Pad) => ("Move", "Use the left stick"),
        (0, Touch) => ("Move", "Drag anywhere to walk"),
        (1, Keys) => ("Dash", "Press Space. Nothing hurts you mid-dash"),
        (1, Pad) => ("Dash", "Press A. Nothing hurts you mid-dash"),
        (1, Touch) => ("Dash", "Tap DASH. Nothing hurts you mid-dash"),
        (2, Keys) => ("Fight", "Aim with the mouse. Your gun fires itself"),
        (2, Pad) => ("Fight", "Aim with the right stick. Get 5 kills"),
        (2, Touch) => ("Fight", "You aim and fire on your own. Get 5 kills"),
        (3, _) => ("Level up", "Walk over the blue gems, pick a power"),
        (_, Keys) => ("Ultimate", "Press R to clear the screen"),
        (_, Pad) => ("Ultimate", "Press RB to clear the screen"),
        (_, Touch) => ("Ultimate", "Tap ☢️ to clear the screen"),
    }
}

/// Dashing is optional: the step gives way so it never blocks the rest.
const DASH_WAIT: f32 = 12.0;
/// Seconds a first run takes to reach full strength.
const EASE_T: f32 = 180.0;

impl Game {
    /// 0..1: how close this run is to its difficulty's real strength. Always 1,
    /// except on a player's first Infinite run, which ramps up over three minutes
    /// (smaller waves worth more XP, softer hits, no early rush, a frailer boss).
    pub fn ease_in(&self) -> f32 {
        if self.first_run {
            (self.time / EASE_T).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    pub fn device(&self) -> Device {
        if self.input.pad_active {
            Device::Pad
        } else if self.input.is_touch {
            Device::Touch
        } else {
            Device::Keys
        }
    }

    pub fn start_tutorial(&mut self) {
        self.tutorial = Some(Tutorial {
            step: 0,
            t: 0.0,
            start_pos: self.player.pos,
            start_kills: self.kills,
            start_level: self.player.level,
            dashes: self.player.dash_id,
        });
    }

    pub fn tick_tutorial(&mut self, dt: f32) {
        if self.phase == Phase::Paused {
            return;
        }
        let Some(tu) = self.tutorial.as_mut() else { return };
        tu.t += dt;
        let done = match tu.step {
            0 => self.player.pos.dist(tu.start_pos) > 260.0,
            1 => self.player.dash_id > tu.dashes || tu.t > DASH_WAIT,
            2 => self.kills >= tu.start_kills + 5,
            3 => self.player.level > tu.start_level && self.phase == Phase::Playing,
            4 => self.ult_uses > 0 || tu.t > 90.0,
            _ => false,
        };
        if done {
            tu.step += 1;
            tu.t = 0.0;
            self.audio.play(crate::audio::Sfx::UiSelect);
            if tu.step >= STEPS {
                self.tutorial = None;
                self.toast = Some(("Tutorial complete. Good luck out there, courier!".into(), 3.0));
                self.ui_out.push(("tutorial", "done".into()));
            } else if tu.step == 4 {
                // let them feel the ultimate
                self.player.ult = 1.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Action;

    /// Phones show the instruction on one line at a readable size.
    #[test]
    fn steps_name_one_control_and_stay_short() {
        for step in 0..STEPS {
            for dev in [Device::Keys, Device::Pad, Device::Touch] {
                let (title, how) = step_text(step, dev);
                assert!(!title.is_empty() && how.chars().count() <= 42, "{how}");
                assert!(!how.contains(" / "), "one device at a time: {how}");
            }
            let touch = step_text(step, Device::Touch).1;
            assert!(!touch.contains("Press") && !touch.contains("mouse"), "{touch}");
        }
    }

    /// Someone who puts the phone down on their very first run, and only taps
    /// the first card at each level-up, still gets a power early and a minute
    /// of play. (Before the easing, the unluckiest start lasted 38 seconds.)
    #[test]
    fn a_first_run_gives_a_beginner_a_minute() {
        for seed in [77u64, 154, 231, 308, 385, 462] {
            let mut g = Game::new(seed);
            g.screen = v2(390.0, 844.0);
            g.input.is_touch = true;
            g.start("diff=survivor;tutorial=1");
            let (mut ts, mut first_power) = (0.0, f32::MAX);
            while g.time < 60.0 {
                ts += 16.7;
                if g.phase == Phase::LevelUp {
                    first_power = first_power.min(g.time);
                    g.levelup_t = 1.0;
                    g.input.actions.push(Action::Pick1);
                }
                assert!(!matches!(g.phase, Phase::Dying | Phase::GameOver), "seed {seed} died at {:.0}s", g.time);
                g.frame(ts);
            }
            assert!(first_power < 30.0, "seed {seed}: first power at {first_power:.0}s");
        }
    }
}
