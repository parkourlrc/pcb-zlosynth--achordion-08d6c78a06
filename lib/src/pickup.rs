//! Soft takeover of pot-controlled parameters.
//!
//! When enabled, the parameter keeps its value until the pot reaches it,
//! either by getting close to it, or by crossing it between two readings.

#[allow(unused_imports)]
use micromath::F32Ext;

// How close the pot has to get to the parameter's value to catch it.
const TOLERANCE: f32 = 0.01;

#[derive(Clone, Copy, Default)]
pub struct Pickup {
    caught: bool,
    previous_pot: Option<f32>,
}

impl Pickup {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed a pot reading while the pot is assigned to the parameter.
    ///
    /// Returns true if the pot is in control of the parameter.
    pub fn update(&mut self, value: f32, pot: f32) -> bool {
        if !self.caught {
            let close = (pot - value).abs() < TOLERANCE;
            let crossed = self
                .previous_pot
                .map_or(false, |previous| (previous - value) * (pot - value) <= 0.0);
            self.caught = close || crossed;
            self.previous_pot = Some(pot);
        }
        self.caught
    }

    /// Mark the parameter as uncaught. This should be called whenever the pot
    /// gets assigned to another parameter.
    pub fn release(&mut self) {
        self.caught = false;
        self.previous_pot = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_pot_is_away_from_value_it_does_not_catch() {
        let mut pickup = Pickup::new();
        assert!(!pickup.update(0.5, 0.2));
        assert!(!pickup.update(0.5, 0.3));
    }

    #[test]
    fn when_pot_gets_close_to_value_it_catches() {
        let mut pickup = Pickup::new();
        assert!(!pickup.update(0.5, 0.2));
        assert!(pickup.update(0.5, 0.495));
    }

    #[test]
    fn when_pot_starts_on_value_it_catches() {
        let mut pickup = Pickup::new();
        assert!(pickup.update(0.5, 0.5));
    }

    #[test]
    fn when_pot_crosses_value_it_catches() {
        let mut pickup = Pickup::new();
        assert!(!pickup.update(0.5, 0.4));
        assert!(pickup.update(0.5, 0.6));

        let mut pickup = Pickup::new();
        assert!(!pickup.update(0.5, 0.6));
        assert!(pickup.update(0.5, 0.4));
    }

    #[test]
    fn once_caught_it_stays_caught() {
        let mut pickup = Pickup::new();
        assert!(pickup.update(0.5, 0.5));
        assert!(pickup.update(0.5, 0.9));
    }

    #[test]
    fn when_released_it_must_be_caught_again() {
        let mut pickup = Pickup::new();
        assert!(pickup.update(0.5, 0.5));
        pickup.release();
        assert!(!pickup.update(0.5, 0.9));
    }

    #[test]
    fn jump_between_release_and_update_is_not_considered_crossing() {
        let mut pickup = Pickup::new();
        assert!(!pickup.update(0.5, 0.2));
        pickup.release();
        assert!(!pickup.update(0.5, 0.8));
    }
}

#[cfg(test)]
mod shift_tests {
    use super::*;

    // Mirrors the call pattern of Controls::reconcile_*: primary is released
    // each tick while shift is held, and updated each tick otherwise.
    #[test]
    fn primary_stays_put_after_shift_until_pot_returns() {
        let mut pickup = Pickup::new();
        let mut value = 0.5;
        let mut tick = |shift: bool, pot: f32, value: &mut f32| {
            if shift {
                pickup.release();
            } else if pickup.update(*value, pot) {
                *value = pot;
            }
        };

        tick(false, 0.5, &mut value);
        for pot in [0.5, 0.6, 0.7, 0.8] {
            tick(true, pot, &mut value);
        }
        for _ in 0..5 {
            tick(false, 0.8, &mut value);
        }
        assert_eq!(value, 0.5);
        tick(false, 0.6, &mut value);
        tick(false, 0.45, &mut value);
        assert_eq!(value, 0.45);
    }
}
