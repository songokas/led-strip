use apds9960::Apds9960;
use embedded_hal::digital::InputPin;
use hal::blocking::i2c;
use nb::block;
use ufmt::derive::uDebug;

use crate::clock::millis;

pub type GestureData = [u8; 24];

pub enum SensorDeviceMode<T> {
    Light(SensorDevice<T, LightSensor>),
    Gesture(SensorDevice<T, GestureSensor>),
}

pub struct SensorDevice<T, S> {
    pub sensor: Apds9960<T>,
    pub state: S,
}

impl<T, E> SensorDevice<T, LightSensor>
where
    T: i2c::Write<Error = E> + i2c::Read<Error = E> + i2c::WriteRead<Error = E>,
    E: core::fmt::Debug,
{
    pub fn enable(&mut self) {
        self.sensor.enable_light().unwrap();
        self.sensor.enable_proximity().unwrap();
    }

    pub fn disable(&mut self) {
        self.sensor.disable_light().unwrap();
        self.sensor.disable_proximity().unwrap();
    }

    pub fn lux(&mut self) -> u8 {
        let light_data = block!(self.sensor.read_light()).unwrap();
        self.state.light_index = if self.state.light_index >= (self.state.light_measures.len() - 1)
        {
            0
        } else {
            self.state.light_index + 1
        };
        self.state.light_measures[self.state.light_index] = light_data.clear;
        let light =
            self.state.light_measures.iter().sum::<u16>() / self.state.light_measures.len() as u16;

        light as u8
    }

    pub fn proximity(&mut self) -> u8 {
        block!(self.sensor.read_proximity()).unwrap()
    }

    pub fn data(&self) -> &LightSensor {
        &self.state
    }

    pub fn elapsed(&self) -> u32 {
        millis() - self.state.start_time
    }
}

impl<T, E> SensorDevice<T, GestureSensor>
where
    T: i2c::Write<Error = E> + i2c::Read<Error = E> + i2c::WriteRead<Error = E>,
    E: core::fmt::Debug,
{
    pub fn enable(&mut self) {
        self.sensor.enable_gesture().unwrap();
        self.sensor.enable_gesture_mode().unwrap();
    }

    pub fn disable(&mut self) {
        self.sensor.disable_gesture().unwrap();
        self.sensor.disable_gesture_mode().unwrap();
    }

    pub fn read_gesture(&mut self, gesture_data: &mut GestureData) -> Gesture {
        block!(self.sensor.read_gesture_data(&mut gesture_data[..])).unwrap();
        interpret_gesture(gesture_data)
    }

    pub fn elapsed(&self) -> u32 {
        millis() - self.state.start_time
    }
}

impl<T, E> From<SensorDevice<T, GestureSensor>> for SensorDevice<T, LightSensor>
where
    T: i2c::Write<Error = E> + i2c::Read<Error = E> + i2c::WriteRead<Error = E>,
    E: core::fmt::Debug,
{
    fn from(mut value: SensorDevice<T, GestureSensor>) -> Self {
        value.disable();
        let mut sensor = Self {
            sensor: value.sensor,
            state: LightSensor::new(),
        };
        sensor.enable();
        sensor
    }
}

impl<T, E> From<SensorDevice<T, LightSensor>> for SensorDevice<T, GestureSensor>
where
    T: i2c::Write<Error = E> + i2c::Read<Error = E> + i2c::WriteRead<Error = E>,
    E: core::fmt::Debug,
{
    fn from(mut value: SensorDevice<T, LightSensor>) -> Self {
        value.disable();
        let mut sensor = Self {
            sensor: value.sensor,
            state: GestureSensor::new(),
        };
        sensor.enable();
        sensor
    }
}

#[derive(uDebug)]
pub struct LightSensor {
    start_time: u32,
    light_measures: [u16; 16],
    light_index: usize,
}

impl LightSensor {
    pub fn new() -> Self {
        Self {
            start_time: millis(),
            light_measures: [0; 16],
            light_index: 0,
        }
    }
}

#[derive(uDebug)]
pub struct GestureSensor {
    start_time: u32,
}

impl GestureSensor {
    pub fn new() -> Self {
        Self {
            start_time: millis(),
        }
    }
}

pub struct MotionSensor<P> {
    pub pin: P,
}

impl<P> MotionSensor<P>
where
    P: InputPin,
{
    pub fn someone_moving(&mut self) -> bool {
        self.pin.is_high().unwrap()
    }
}

#[derive(uDebug)]
pub enum Gesture {
    // Top,
    // Right,
    // Bottom,
    Left,
    None,
}

// TODO support all gestures
// at the moment try to identify any movement
fn interpret_gesture(gesture_data: &GestureData) -> Gesture {
    let mut count = 0;
    for i in gesture_data {
        if i > &4 {
            count += 1;
        }
    }
    if count > 3 {
        Gesture::Left
    } else {
        Gesture::None
    }
}
