#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

use apds9960::Apds9960;
use arduino_hal::I2c;

use rand_core::RngCore;
use ufmt::uwriteln;

use crate::{
    clock::millis_init,
    led_strip::{LedStrip, RgbColor},
    random::CountingRng,
    sensors::{Gesture, LightSensor, MotionSensor, SensorDevice, SensorDeviceMode},
};

mod clock;
mod led_strip;
mod random;
mod sensors;

const SWITCH_ON_PROXIMITY: u8 = 10;
const LIGHT_MIN_INTENSITY: u8 = 1;
const GUESTURE_MODE_MAX_ELAPSED_MS: u32 = 10000;

#[cfg(not(doc))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    // disable interrupts - firmware has panicked so no ISRs should continue running

    use arduino_hal::prelude::_unwrap_infallible_UnwrapInfallible;
    use core::fmt::Write;
    avr_device::interrupt::disable();

    // get the peripherals so we can access serial and the LED.
    //
    // SAFETY: Because main() already has references to the peripherals this is an unsafe
    // operation - but because no other code can run after the panic handler was called,
    // we know it is okay.
    let dp = unsafe { arduino_hal::Peripherals::steal() };
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    struct WriteWrapper<'a, W: ufmt::uWrite>(&'a mut W);

    impl<'a, W: ufmt::uWrite> Write for WriteWrapper<'a, W> {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            self.0.write_str(s).map_err(|_| core::fmt::Error)
        }
    }

    _ = uwriteln!(&mut serial, "Firmware panic!\r");
    _ = write!(&mut WriteWrapper(&mut serial), "{}", info.message());

    // Accessing the panic info unfortunately means that the optimizer can no longer remove panic
    // messages from the resulting binary.  This leads to an explosion of SRAM usage, quickly
    // surpassing available space.
    //
    // If you need precise panic info, currently your best bet is disabling `overflow-checks` and
    // `debug-assertions` in the build profile and structuring your code such that panics never
    // include a message payload.  For example, instead of calling `.unwrap()`, use these macros:
    //
    // #[macro_export]
    // macro_rules! unwrap_result {
    //     ($v:expr) => {
    //         match $v {
    //             Ok(v) => v,
    //             Err(_) => panic!(),
    //         }
    //     };
    // }
    //
    // #[macro_export]
    // macro_rules! unwrap_option {
    //     ($v:expr) => {
    //         match $v {
    //             Some(v) => v,
    //             None => panic!(),
    //         }
    //     };
    // }

    // Print panic location:
    if let Some(loc) = info.location() {
        uwriteln!(
            &mut serial,
            "  At {}:{}:{}\r",
            loc.file(),
            loc.line(),
            loc.column(),
        )
        .unwrap_infallible();
    }

    // Blink LED rapidly
    let mut led = pins.d13.into_output();
    loop {
        led.toggle();
        arduino_hal::delay_ms(500);
    }
}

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

    let mut light_sensor = SensorDevice {
        sensor,
        state: LightSensor::new(),
    };
    light_sensor.enable();
    let mut sensor_mode = SensorDeviceMode::Light(light_sensor);

    let mut current_lux = 0;
    let mut current_color = RgbColor::Green;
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

    let mut rng = CountingRng::new(random_pin.analog_read(&mut adc) as u64);

    uwriteln!(&mut serial, "Start",).unwrap();

    loop {
        sensor_mode = match sensor_mode {
            SensorDeviceMode::Gesture(mut sensor) => {
                if sensor.elapsed() > GUESTURE_MODE_MAX_ELAPSED_MS {
                    uwriteln!(&mut serial, "Into light mode").unwrap();
                    SensorDeviceMode::Light(sensor.into())
                } else {
                    match sensor.read_gesture(&mut gesture_data) {
                        Gesture::None => SensorDeviceMode::Gesture(sensor),
                        g => {
                            uwriteln!(
                                &mut serial,
                                "Gesture: {:?} Gesture data: {:?}",
                                g,
                                gesture_data
                            )
                            .unwrap();
                            rng.seed(&gesture_data);

                            current_color = rng.next_u32().into();

                            uwriteln!(&mut serial, "Color {:?}", current_color).unwrap();
                            led.off();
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
                    uwriteln!(&mut serial, "Into gesture mode").unwrap();
                    SensorDeviceMode::Gesture(sensor.into())
                } else {
                    current_lux = sensor.lux();
                    uwriteln!(&mut serial, "Lux {} {:?}", current_lux, &sensor.data()).unwrap();
                    SensorDeviceMode::Light(sensor)
                }
            }
        };

        if motion_sensor.someone_moving() && !led.is_on() && current_lux < LIGHT_MIN_INTENSITY {
            uwriteln!(&mut serial, "Led on").unwrap();
            led.on(current_color);
        } else if led.is_on() && !motion_sensor.someone_moving() {
            uwriteln!(&mut serial, "Led off").unwrap();
            led.off();
        }
        arduino_hal::delay_ms(100);
    }
}
