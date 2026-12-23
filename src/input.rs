//! Input actions and key bindings. Key handlers translate `KeyboardEvent.code`
//! into `Action`s through a rebindable table; gamepads and touch buttons push
//! actions directly. The sim only ever sees actions.

use crate::game::Input;
use crate::math::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Dash,
    Ult,
    Interact,
    Ping,
    Pause,
    Ability,
    AutoAim,
    Minimap,
    Music,
    Fps,
    Pick1,
    Pick2,
    Pick3,
    Reroll,
    Banish,
    Skip,
    Confirm,
    Prev,
    Next,
    Reload,
    Swap,
    Emote,
}

pub const ACTIONS: [Action; 26] = [
    Action::Up,
    Action::Down,
    Action::Left,
    Action::Right,
    Action::Dash,
    Action::Ult,
    Action::Interact,
    Action::Ping,
    Action::Pause,
    Action::Ability,
    Action::AutoAim,
    Action::Minimap,
    Action::Music,
    Action::Fps,
    Action::Pick1,
    Action::Pick2,
    Action::Pick3,
    Action::Reroll,
    Action::Banish,
    Action::Skip,
    Action::Confirm,
    Action::Prev,
    Action::Next,
    Action::Reload,
    Action::Swap,
    Action::Emote,
];

impl Action {
    pub fn id(self) -> &'static str {
        match self {
            Action::Up => "up",
            Action::Down => "down",
            Action::Left => "left",
            Action::Right => "right",
            Action::Dash => "dash",
            Action::Ult => "ult",
            Action::Interact => "interact",
            Action::Ping => "ping",
            Action::Pause => "pause",
            Action::Ability => "ability",
            Action::AutoAim => "autoaim",
            Action::Minimap => "minimap",
            Action::Music => "music",
            Action::Fps => "fps",
            Action::Pick1 => "pick1",
            Action::Pick2 => "pick2",
            Action::Pick3 => "pick3",
            Action::Reroll => "reroll",
            Action::Banish => "banish",
            Action::Skip => "skip",
            Action::Confirm => "confirm",
            Action::Prev => "prev",
            Action::Next => "next",
            Action::Reload => "reload",
            Action::Swap => "swap",
            Action::Emote => "emote",
        }
    }

    pub fn from_id(s: &str) -> Option<Action> {
        ACTIONS.iter().copied().find(|a| a.id() == s)
    }

    /// Movement actions are held, everything else fires on press.
    pub fn is_held(self) -> bool {
        matches!(self, Action::Up | Action::Down | Action::Left | Action::Right)
    }

    fn defaults(self) -> &'static [&'static str] {
        match self {
            Action::Up => &["KeyW", "ArrowUp", "KeyZ"],
            Action::Down => &["KeyS", "ArrowDown"],
            Action::Left => &["KeyA", "ArrowLeft"],
            Action::Right => &["KeyD", "ArrowRight"],
            Action::Dash => &["Space", "ShiftLeft", "ShiftRight"],
            Action::Ult => &["KeyR", "KeyE"],
            Action::Interact => &["KeyE"],
            Action::Ping => &["KeyG"],
            Action::Pause => &["Escape", "KeyP"],
            Action::Ability => &["KeyQ"],
            Action::AutoAim => &["KeyF"],
            Action::Minimap => &["KeyN"],
            Action::Music => &["KeyM"],
            Action::Fps => &["Backquote"],
            Action::Pick1 => &["Digit1", "Numpad1"],
            Action::Pick2 => &["Digit2", "Numpad2"],
            Action::Pick3 => &["Digit3", "Numpad3"],
            Action::Reroll => &["KeyR"],
            Action::Banish => &["KeyB"],
            Action::Skip => &["KeyX"],
            Action::Confirm => &["Enter", "Space"],
            Action::Prev => &["ArrowLeft", "KeyA", "ArrowUp"],
            Action::Next => &["ArrowRight", "KeyD", "ArrowDown"],
            Action::Reload => &["KeyC"],
            Action::Swap => &["Tab", "KeyX"],
            Action::Emote => &["KeyY"],
        }
    }
}

/// code -> actions, in priority order (the first action that applies wins).
pub struct Bindings {
    codes: Vec<(String, Vec<Action>)>,
}

impl Default for Bindings {
    fn default() -> Self {
        let mut b = Bindings { codes: Vec::new() };
        // Interact is listed before Ult so E opens doors when there is one.
        let order = [Action::Interact];
        for a in order.iter().chain(ACTIONS.iter().filter(|a| !order.contains(a))) {
            for c in a.defaults() {
                b.add(c, *a);
            }
        }
        b
    }
}

impl Bindings {
    fn add(&mut self, code: &str, a: Action) {
        match self.codes.iter_mut().find(|(c, _)| c == code) {
            Some((_, v)) => {
                if !v.contains(&a) {
                    v.push(a)
                }
            }
            None => self.codes.push((code.to_string(), vec![a])),
        }
    }

    pub fn actions(&self, code: &str) -> &[Action] {
        self.codes
            .iter()
            .find(|(c, _)| c == code)
            .map(|(_, v)| v.as_slice())
            .unwrap_or(&[])
    }

    /// Codes bound to an action (for the settings screen).
    pub fn codes_for(&self, a: Action) -> Vec<&str> {
        self.codes
            .iter()
            .filter(|(_, v)| v.contains(&a))
            .map(|(c, _)| c.as_str())
            .collect()
    }

    /// Rebind: `action=Code,Code;action=Code` replaces those actions' keys.
    pub fn apply(&mut self, spec: &str) {
        for kv in spec.split(';') {
            let Some((a, codes)) = kv.split_once('=') else {
                continue;
            };
            let Some(act) = Action::from_id(a.trim()) else {
                continue;
            };
            for (_, v) in self.codes.iter_mut() {
                v.retain(|x| *x != act);
            }
            for c in codes.split(',').map(str::trim).filter(|c| !c.is_empty()) {
                self.add(c, act);
            }
        }
        self.codes.retain(|(_, v)| !v.is_empty());
    }

    /// `action=Code,Code;...` for every action (sent to the settings UI).
    pub fn to_spec(&self) -> String {
        ACTIONS
            .iter()
            .map(|a| format!("{}={}", a.id(), self.codes_for(*a).join(",")))
            .collect::<Vec<_>>()
            .join(";")
    }
}

/// How far a right-side touch moves before it's a drag, and how long it can
/// last and still be a tap.
const TAP_SLOP: f32 = 14.0;
const TAP_MS: f64 = 350.0;
/// The floating stick's throw, in CSS px.
const STICK_R: f32 = 60.0;

/// Touch gestures. The left half is a floating stick and a right-side tap
/// dashes, as always; but a right-side *drag* is a stick too, so one thumb on
/// either side can play. With a stick held, a touch on the other half dashes
/// at once (no waiting to see whether it's a tap).
impl Input {
    fn grab_stick(&mut self, id: i32, at: V2, right: bool) {
        self.joy_id = Some(id);
        self.joy_origin = at;
        self.joy_pos = at;
        self.joy_right = right;
        self.touch_active = true;
        self.touch_move = V2::ZERO;
    }

    pub fn touch_down(&mut self, id: i32, p: V2, screen_w: f32, now: f64) {
        let right = p.x >= screen_w * 0.5;
        if self.joy_id.is_some() {
            if right != self.joy_right {
                self.dash_req = true;
            }
        } else if right {
            self.tap = Some((id, p, now));
        } else {
            self.grab_stick(id, p, false);
        }
    }

    pub fn touch_drag(&mut self, id: i32, p: V2) {
        if let Some((tid, at, _)) = self.tap {
            if tid == id && self.joy_id.is_none() && p.dist(at) > TAP_SLOP {
                self.tap = None;
                self.grab_stick(id, at, true);
            }
        }
        if self.joy_id != Some(id) {
            return;
        }
        let mut d = p - self.joy_origin;
        if d.len() > STICK_R {
            // floating stick: drag the origin along
            self.joy_origin += d.norm() * (d.len() - STICK_R);
            d = p - self.joy_origin;
        }
        self.joy_pos = p;
        self.touch_move = d * (1.0 / STICK_R);
    }

    /// `cancelled`: the system took the touch away, so it's never a tap.
    pub fn touch_up(&mut self, id: i32, now: f64, cancelled: bool) {
        if let Some((tid, _, at)) = self.tap {
            if tid == id {
                self.tap = None;
                if !cancelled && now - at <= TAP_MS {
                    self.dash_req = true;
                }
            }
        }
        if self.joy_id == Some(id) {
            self.joy_id = None;
            self.touch_active = false;
            self.touch_move = V2::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f32 = 390.0;

    #[test]
    fn a_left_drag_moves_and_a_right_tap_dashes() {
        let mut i = Input::default();
        i.touch_down(1, v2(90.0, 600.0), W, 0.0);
        i.touch_drag(1, v2(150.0, 600.0));
        assert!(i.touch_active && i.touch_move.x > 0.9);
        // the other thumb dashes the moment it lands
        i.touch_down(2, v2(300.0, 600.0), W, 100.0);
        assert!(std::mem::take(&mut i.dash_req), "two-thumb dash is instant");
        i.touch_up(2, 150.0, false);
        assert!(!i.dash_req, "and only fires once");
        i.touch_up(1, 900.0, false);
        assert!(!i.touch_active && i.touch_move == V2::ZERO && !i.dash_req);
        // a tap with nothing else held
        i.touch_down(3, v2(300.0, 600.0), W, 1000.0);
        assert!(!i.dash_req);
        i.touch_up(3, 1080.0, false);
        assert!(i.dash_req);
    }

    #[test]
    fn one_thumb_on_the_right_can_steer_without_dashing() {
        let mut i = Input::default();
        i.touch_down(1, v2(320.0, 600.0), W, 0.0);
        i.touch_drag(1, v2(325.0, 603.0));
        assert!(!i.touch_active, "a wobble isn't a drag yet");
        i.touch_drag(1, v2(320.0, 540.0));
        assert!(i.touch_active && i.touch_move.y < -0.9, "it steers");
        // the left thumb is now the dash side
        i.touch_down(2, v2(60.0, 600.0), W, 200.0);
        assert!(std::mem::take(&mut i.dash_req));
        i.touch_up(1, 300.0, false);
        assert!(!i.dash_req && !i.touch_active, "letting go of the stick doesn't dash");
    }

    #[test]
    fn resting_or_cancelled_touches_never_dash() {
        let mut i = Input::default();
        i.touch_down(1, v2(320.0, 600.0), W, 0.0);
        i.touch_up(1, 2000.0, false);
        i.touch_down(2, v2(320.0, 600.0), W, 3000.0);
        i.touch_up(2, 3050.0, true);
        assert!(!i.dash_req);
    }

    #[test]
    fn defaults_and_rebinding() {
        let mut b = Bindings::default();
        assert_eq!(b.actions("KeyE")[0], Action::Interact);
        assert!(b.actions("KeyE").contains(&Action::Ult));
        assert!(b.actions("KeyA").contains(&Action::Left));
        b.apply("dash=KeyJ;bogus=KeyV");
        assert!(!b.actions("Space").contains(&Action::Dash));
        assert!(b.actions("Space").contains(&Action::Confirm));
        assert_eq!(b.actions("KeyJ"), &[Action::Dash]);
        let spec = b.to_spec();
        let mut c = Bindings::default();
        c.apply(&spec);
        assert_eq!(c.actions("KeyJ"), &[Action::Dash]);
    }
}
