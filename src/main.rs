#![no_std]
#![no_main]

use arduino_hal::I2c;
use nb::block;
use panic_halt as _;
use apds9960::Apds9960;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    let i2c = I2c::new(dp.TWI, pins.a4.into_pull_up_input(), pins.a5.into_pull_up_input(), 50000);
    let mut sensor = Apds9960::new(i2c);
    sensor.enable().unwrap();
    sensor.enable_light().unwrap();
    //sensor.enable_gesture().unwrap();
    //sensor.enable_gesture_mode().unwrap();
    let mut gesture_data = [0; 6*4];


    let mut red_pin = pins.d10.into_output();
    let mut green_pin = pins.d9.into_output();
    let mut blue_pin = pins.d6.into_output();

    let motion_pin = pins.d2.into_pull_up_input();
    let mut motion_detected = false;
    ufmt::uwriteln!(&mut serial, "Start").unwrap();

    loop {


        let light_data = block!(sensor.read_light()).unwrap();
        // let _result = sensor.read_gesture_data(&mut gesture_data);
        ufmt::uwriteln!(&mut serial,
            "Clear: {}, Red: {}, Green: {}, Blue: {}, Gesture: {:?}",
            light_data.clear,
            light_data.red,
            light_data.green,
            light_data.blue,
            gesture_data
        ).unwrap();
        // ufmt::uwriteln!(&mut serial,
        //     "Gesture: {:?}",
        //     gesture_data
        // ).unwrap();

        if motion_pin.is_high() && !motion_detected && light_data.clear == 0 {
            motion_detected = true;
            ufmt::uwriteln!(&mut serial, "Motion started").unwrap();
            green_pin.set_high();
        } else if motion_pin.is_low() && motion_detected {
            motion_detected = false;
            ufmt::uwriteln!(&mut serial, "Motion finished").unwrap();
            green_pin.set_low();
        }
        arduino_hal::delay_ms(100);
    }
}
