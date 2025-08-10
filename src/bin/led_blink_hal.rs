#![no_std]
#![no_main]

use cortex_m_rt::entry;
use stm32f4xx_hal::{pac, prelude::*};

// Import the panic handler and other necessary components
use defmt_rtt as _; // global logger
use panic_probe as _;

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let _rcc = dp.RCC.constrain();
    
    // Configure multiple GPIO ports
    let gpiod = dp.GPIOD.split();
    
    // Create LED pins
    let mut green_led = gpiod.pd12.into_push_pull_output();
    let mut orange_led = gpiod.pd13.into_push_pull_output();
    let mut red_led = gpiod.pd14.into_push_pull_output();
    let mut blue_led = gpiod.pd15.into_push_pull_output();
    
    // Turn off all LEDs initially
    green_led.set_low();
    orange_led.set_low();
    red_led.set_low();
    blue_led.set_low();
    
    let mut current_led = 0; // 0=Green, 1=Orange, 2=Red, 3=Blue
    
    loop {
        // Turn off all LEDs
        green_led.set_low();
        orange_led.set_low();
        red_led.set_low();
        blue_led.set_low();
        
        // Toggle current LED
        match current_led {
            0 => {
                green_led.toggle();
                defmt::println!("Green LED toggled");
            }
            1 => {
                orange_led.toggle();
                defmt::println!("Orange LED toggled");
            }
            2 => {
                red_led.toggle();
                defmt::println!("Red LED toggled");
            }
            3 => {
                blue_led.toggle();
                defmt::println!("Blue LED toggled");
            }
            _ => {}
        }
        
        cortex_m::asm::delay(8_000_000);
        
        // Move to next LED
        current_led = (current_led + 1) % 4;
    }
}

// same panicking *behavior* as `panic-probe` but doesn't print a panic message
// this prevents the panic message being printed *twice* when `defmt::panic` is invoked
#[defmt::panic_handler]
fn panic() -> ! {
    cortex_m::asm::udf()
}