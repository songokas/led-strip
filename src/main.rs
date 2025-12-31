#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

use apds9960::Apds9960;
use arduino_hal::I2c;
use panic_halt as _;

use rand_core::{RngCore, SeedableRng};
use wyhash::WyRng;

use crate::{
    clock::millis_init,
    led_strip::{LedStrip, AVAILABLE_LIGHTS},
    sensors::{Gesture, LightSensor, MotionSensor, SensorDevice, SensorDeviceMode},
};

mod clock;
mod led_strip;
mod sensors;

const SWITCH_ON_PROXIMITY: u8 = 20;
const LIGHT_MIN_INTENSITY: u8 = 2;
const GUESTURE_MODE_MAX_ELAPSED_MS: u32 = 10000;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    let i2c = I2c::new(
        dp.TWI,
        pins.a4.into_pull_up_input(),
        pins.a5.into_pull_up_input(),
        50000,
    );

    millis_init(dp.TC0);
    // Enable interrupts globally
    unsafe { avr_device::interrupt::enable() };

    let mut adc = arduino_hal::Adc::new(dp.ADC, Default::default());
    let mut sensor = Apds9960::new(i2c);
    sensor.enable().unwrap();
    // sensor.disable_light().unwrap();
    // sensor.disable_proximity().unwrap();
    // sensor.enable_gesture().unwrap();
    // sensor.enable_gesture_mode().unwrap();

    let mut light_sensor = SensorDevice {
        sensor,
        state: LightSensor::new(),
    };
    light_sensor.enable();
    let mut sensor_mode = SensorDeviceMode::Light(light_sensor);

    let mut current_lux = 0;
    let mut current_color = 0;
    let mut gesture_data = [0; 6 * 4];

    // pwm example
    // let timer0 = Timer0Pwm::new(dp.TC0, Prescaler::Prescale64);
    // let timer1 = Timer1Pwm::new(dp.TC1, Prescaler::Prescale64);
    // let mut green_pin = pins.d10.into_output().into_pwm(&timer);
    // green_pin.set_duty(200);
    // green_pin.enable();
    // green_pin.disable();
    let mut led = LedStrip {
        red_pin: pins.d9.into_output(),
        blue_pin: pins.d6.into_output(),
        green_pin: pins.d10.into_output(),
    };
    let mut motion_sensor = MotionSensor {
        pin: pins.d2.into_pull_up_input(),
    };
    let random_pin = pins.a1.into_analog_input(&mut adc);

    ufmt::uwriteln!(&mut serial, "Start",).unwrap();

    loop {
        sensor_mode = match sensor_mode {
            SensorDeviceMode::Gesture(mut sensor) => {
                if sensor.elapsed() > GUESTURE_MODE_MAX_ELAPSED_MS {
                    ufmt::uwriteln!(&mut serial, "Into light mode").unwrap();
                    SensorDeviceMode::Light(sensor.into())
                } else {
                    match sensor.read_gesture(&mut gesture_data) {
                        Gesture::None => SensorDeviceMode::Gesture(sensor),
                        g => {
                            ufmt::uwriteln!(
                                &mut serial,
                                "Gesture: {:?} Gesture data: {:?}",
                                g,
                                gesture_data
                            )
                            .unwrap();
                            let random_analog_signal = random_pin.analog_read(&mut adc);
                            let random_gesture_signal: [u8; 8] =
                                gesture_data[0..8].try_into().unwrap();
                            let random_signal = u64::from_be_bytes(random_gesture_signal)
                                .wrapping_mul(random_analog_signal as u64);
                            let mut rng = WyRng::seed_from_u64(random_signal);
                            current_color = rng.next_u32() as usize % AVAILABLE_LIGHTS.len();

                            ufmt::uwriteln!(
                                &mut serial,
                                "Signal {:?} Color index {}",
                                random_signal,
                                current_color
                            )
                            .unwrap();
                            led.on(current_color);
                            arduino_hal::delay_ms(1000);
                            SensorDeviceMode::Light(sensor.into())
                        }
                    }
                }
            }
            SensorDeviceMode::Light(mut sensor) => {
                if sensor.proximity() > SWITCH_ON_PROXIMITY
                    && sensor.elapsed() > GUESTURE_MODE_MAX_ELAPSED_MS
                {
                    ufmt::uwriteln!(&mut serial, "Into gesture mode").unwrap();
                    SensorDeviceMode::Gesture(sensor.into())
                } else {
                    current_lux = sensor.lux();
                    ufmt::uwriteln!(&mut serial, "Lux {} {:?}", current_lux, &sensor.data())
                        .unwrap();
                    SensorDeviceMode::Light(sensor)
                }
            }
        };

        if motion_sensor.someone_moving() && !led.is_on() && current_lux < LIGHT_MIN_INTENSITY {
            ufmt::uwriteln!(&mut serial, "Led on").unwrap();
            led.on(current_color);
        } else if led.is_on() && !motion_sensor.someone_moving() {
            ufmt::uwriteln!(&mut serial, "Led off").unwrap();
            led.off();
        }
        arduino_hal::delay_ms(100);
    }
}
