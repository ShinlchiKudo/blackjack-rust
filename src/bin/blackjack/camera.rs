//! The two views of the table: from the outside in the main menu, and from the player's seat.
//! The picture glides between them; while the player sits at the table it never moves.

use loadoutlab_engine::ease_in_out;
use loadoutlab_engine::glam::Vec3;

use crate::layout;

/// Seconds for the way between the two views.
const GLIDE: f32 = 1.0;

/// Where the player sees the table from.
pub struct Camera {
    /// True at the seat, or on the way there.
    seated: bool,
    /// How much of the way to the seat is done: 0 is the view from the outside, 1 the seat.
    way: f32,
}

impl Camera {
    /// The view of the main menu.
    pub fn outside() -> Camera {
        Camera {
            seated: false,
            way: 0.0,
        }
    }

    /// The picture starts to glide to the seat.
    pub fn sit_down(&mut self) {
        self.seated = true;
    }

    /// The picture starts to glide back to the view of the main menu.
    pub fn stand_up(&mut self) {
        self.seated = false;
    }

    /// Where the way ends.
    fn goal(&self) -> f32 {
        if self.seated { 1.0 } else { 0.0 }
    }

    /// True while the picture glides.
    pub fn is_moving(&self) -> bool {
        self.way != self.goal()
    }

    /// Lets time pass.
    pub fn update(&mut self, seconds: f32) {
        let step = seconds / GLIDE;
        self.way = if self.seated {
            (self.way + step).min(1.0)
        } else {
            (self.way - step).max(0.0)
        };
    }

    /// The picture is where it is going at once.
    pub fn finish(&mut self) {
        self.way = self.goal();
    }

    /// Where the eyes are and the point they look at.
    pub fn view(&self) -> (Vec3, Vec3) {
        let part = ease_in_out(self.way);
        (
            layout::MENU_EYE.lerp(layout::CAMERA_EYE, part),
            layout::MENU_TARGET.lerp(layout::CAMERA_TARGET, part),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEAT: (Vec3, Vec3) = (layout::CAMERA_EYE, layout::CAMERA_TARGET);
    const MENU: (Vec3, Vec3) = (layout::MENU_EYE, layout::MENU_TARGET);

    #[test]
    fn it_glides_to_the_seat_and_back_without_a_jump() {
        let mut camera = Camera::outside();
        assert!(!camera.is_moving() && camera.view() == MENU);
        for (seated, end) in [(true, SEAT), (false, MENU)] {
            if seated {
                camera.sit_down();
            } else {
                camera.stand_up();
            }
            let mut frames = 0;
            while camera.is_moving() {
                let before = camera.view().0;
                camera.update(0.01);
                let step = camera.view().0.distance(before);
                assert!(step < 0.02 * layout::MENU_EYE.distance(layout::CAMERA_EYE));
                frames += 1;
            }
            assert!((99..=101).contains(&frames));
            // At the seat it must be exactly the view the mouse and the texts count on.
            assert_eq!(camera.view(), end);
        }
    }

    #[test]
    fn a_click_ends_the_way_at_once() {
        let mut camera = Camera::outside();
        camera.sit_down();
        camera.update(0.3);
        camera.finish();
        assert!(!camera.is_moving());
        assert_eq!(camera.view(), SEAT);
    }

    #[test]
    fn it_never_goes_below_the_table() {
        let mut camera = Camera::outside();
        camera.sit_down();
        while camera.is_moving() {
            let (eye, target) = camera.view();
            assert!(eye.y > 0.3 && eye.y > target.y);
            camera.update(0.01);
        }
    }
}
