use arduino_hal::port::{mode, Pin, PinOps};
use ufmt::derive::uDebug;

#[derive(uDebug, Clone, Copy)]
pub enum RgbColor {
    Red,
    Blue,
    Green,
    RedBlue,
    RedBlueGreen,
    BlueGreen,
    RedGreen,
}

impl From<u32> for RgbColor {
    fn from(value: u32) -> Self {
        match value % 7 {
            0 => RgbColor::Red,
            1 => RgbColor::Blue,
            2 => RgbColor::Green,
            3 => RgbColor::RedBlue,
            4 => RgbColor::RedBlueGreen,
            5 => RgbColor::BlueGreen,
            6 => RgbColor::RedGreen,
            _ => panic!("Unknown RgbColor index {value}"),
        }
    }
}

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
    pub fn on(&mut self, color: RgbColor) {
        match color {
            RgbColor::Red => self.red_pin.set_high(),
            RgbColor::Blue => self.blue_pin.set_high(),
            RgbColor::Green => self.green_pin.set_high(),
            RgbColor::RedBlue => {
                self.green_pin.set_high();
            }
            RgbColor::RedBlueGreen => {
                self.red_pin.set_high();
                self.blue_pin.set_high();
                self.green_pin.set_high();
            }
            RgbColor::BlueGreen => {
                self.blue_pin.set_high();
                self.green_pin.set_high();
            }
            RgbColor::RedGreen => {
                self.red_pin.set_high();
                self.green_pin.set_high();
            }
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
