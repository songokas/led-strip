use arduino_hal::port::{mode, Pin, PinOps};

pub enum Rgb {
    Red,
    Blue,
    Green,
}

pub const AVAILABLE_LIGHTS: &[[(Rgb, bool); 3]] = &[
    [(Rgb::Red, true), (Rgb::Blue, true), (Rgb::Green, true)],
    [(Rgb::Red, true), (Rgb::Blue, true), (Rgb::Green, false)],
    [(Rgb::Red, true), (Rgb::Blue, false), (Rgb::Green, false)],
    [(Rgb::Red, false), (Rgb::Blue, false), (Rgb::Green, true)],
    [(Rgb::Red, false), (Rgb::Blue, true), (Rgb::Green, true)],
    [(Rgb::Red, true), (Rgb::Blue, false), (Rgb::Green, true)],
];

pub struct LedStrip<R, B, G> {
    pub red_pin: Pin<mode::Output, R>,
    pub blue_pin: Pin<mode::Output, B>,
    pub green_pin: Pin<mode::Output, G>,
}

impl<R, B, G> LedStrip<R, B, G>
where
    R: PinOps,
    B: PinOps,
    G: PinOps,
{
    pub fn on(&mut self, color_index: usize) {
        if AVAILABLE_LIGHTS[color_index][0].1 {
            self.red_pin.set_high();
        }
        if AVAILABLE_LIGHTS[color_index][1].1 {
            self.blue_pin.set_high();
        }
        if AVAILABLE_LIGHTS[color_index][2].1 {
            self.green_pin.set_high();
        }
    }

    pub fn off(&mut self) {
        self.blue_pin.set_low();
        self.red_pin.set_low();
        self.green_pin.set_low();
    }

    pub fn is_on(&self) -> bool {
        self.blue_pin.is_set_high() || self.red_pin.is_set_high() || self.green_pin.is_set_high()
    }
}
