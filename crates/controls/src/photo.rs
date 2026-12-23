//! Photo mode opened from a vehicle. The game still counts the player as driving, but it moves the
//! photo camera with the walking actions, up / down included, which a car's W and S don't send. Told
//! by the reads: the driving actions the game read a moment ago are no longer read, while the walking
//! axis and photo mode's tab action are. The keys are then the ones on foot.

/// VEH_ACCELERATE, VEH_CAR_ACCELERATE, VEH_MOVE_LR, VEH_CAR_TURN_LR, VEH_FLY_THROTTLE_UP.
const DRIVING: [usize; 5] = [0x0A5, 0x125, 0x09A, 0x122, 0x0B2];
/// MOVE_LR, GAME_MENU_TAB_RIGHT_SECONDARY.
const PHOTO: [usize; 2] = [0x041, 0x1B4];
/// How long it must have looked that way.
const STEADY_MS: u64 = 250;

pub fn watches_action(id: usize) -> bool {
    DRIVING.contains(&id) || PHOTO.contains(&id)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Watch {
    /// The game read the driving actions in this vehicle: that they stop means something.
    drove: bool,
    since: Option<u64>,
}

impl Watch {
    /// One frame. `state` is the player's; the pause menu, where photo mode is opened, keeps what was seen.
    pub fn step(&mut self, now: u64, state: &str, read: impl Fn(usize) -> bool) -> bool {
        if matches!(state, "foot" | "passenger") {
            *self = Self::default();
        }
        if matches!(state, "foot" | "passenger" | "menu") {
            self.since = None;
            return false;
        }
        if DRIVING.iter().any(|&id| read(id)) {
            (self.drove, self.since) = (true, None);
            return false;
        }
        if !self.drove || !PHOTO.iter().all(|&id| read(id)) {
            self.since = None;
            return false;
        }
        now.saturating_sub(*self.since.get_or_insert(now)) >= STEADY_MS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_mode_in_a_car_is_told_by_the_reads() {
        let driving = |id: usize| DRIVING.contains(&id) || id == PHOTO[0];
        let photo = |id: usize| PHOTO.contains(&id);
        let mut w = Watch::default();
        assert!(!w.step(0, "car", photo) && !w.step(5000, "car", photo), "never drove: not told");
        assert!(!w.step(6000, "car", driving));
        assert!(!w.step(7000, "menu", |_| true), "the pause menu");
        assert!(!w.step(8000, "car", photo), "not at once");
        assert!(w.step(8000 + STEADY_MS, "car", photo));
        assert!(!w.step(8300, "car", |_| true), "driving again");
        // Neither read (a cutscene, a phone call): the car's keys stay.
        assert!(!w.step(9000, "car", |id| id == PHOTO[0]) && !w.step(9900, "car", |id| id == PHOTO[0]));
        w.step(10_000, "foot", photo);
        assert!(!w.step(10_100, "car", photo) && !w.step(11_000, "car", photo), "another vehicle starts over");
    }
}
