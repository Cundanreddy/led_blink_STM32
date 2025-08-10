#![no_main]
#![no_std]

use core::ptr;
use cortex_m_rt::entry;

use defmt::println;
// Import the panic handler and other necessary components
use defmt_rtt as _; // global logger
use panic_probe as _;
use stm32f4xx_hal as _; // Ensure device crate is linked for interrupt vectors

// Memory-mapped register addresses for STM32F407
// Clock enable registers
const RCC_AHB1ENR: u32 = 0x40023830;  // AHB1 peripheral clock enable register


// GPIO Port D registers (LED on PD12 - Orange LED)
const GPIOD_MODER: u32 = 0x40020C00;   // GPIOD mode register
const GPIOD_ODR: u32 = 0x40020C14;     // GPIOD output data register

#[entry]
fn main() -> ! {
    
    unsafe {
        // Enable clock for GPIOA, GPIOD, GPIOE, GPIOF (set bits 0, 3, 4, 5 in RCC_AHB1ENR)
        let ahb1enr = ptr::read_volatile(RCC_AHB1ENR as *const u32);
        ptr::write_volatile(RCC_AHB1ENR as *mut u32, ahb1enr | (1 << 3) );

        let mut _odr = ptr::read_volatile(GPIOD_ODR as *const u32);
        // Set PD12 as output (bits 24-25 = 01) - Green LED
        let moder_d = ptr::read_volatile(GPIOD_MODER as *const u32);
        let mut new_moder_d = (moder_d & !(0b11 << 24)) | (0b01 << 24);
        ptr::write_volatile(GPIOD_MODER as *mut u32, new_moder_d);


        // Set PD13 as output (bits 26-27 = 01) - Orange LED
        new_moder_d = (new_moder_d & !(0b11 << 26)) | (0b01 << 26);
        ptr::write_volatile(GPIOD_MODER as *mut u32, new_moder_d);


        // Set PD14 as output (bits 28-29 = 01) - Red LED
        new_moder_d = (new_moder_d & !(0b11 << 28)) | (0b01 << 28);
        ptr::write_volatile(GPIOD_MODER as *mut u32, new_moder_d);


        // Set PD15 as output (bits 30-31 = 01) - Blue LED
        new_moder_d = (new_moder_d & !(0b11 << 30)) | (0b01 << 30);
        ptr::write_volatile(GPIOD_MODER as *mut u32, new_moder_d);

        let mut blink_count = 0;
        let mut current_led = 0; // 0=Green, 1=Orange, 2=Red, 3=Blue

        loop {
            // Turn off all LEDs first
            ptr::write_volatile(GPIOD_ODR as *mut u32, 0);

            // Toggle current LED
            match current_led {
                0 => { // Green LED (PA5)
                    ptr::write_volatile(GPIOD_ODR as *mut u32, _odr ^ (1 << 12));
    
                    println!("Green LED toggled");
                }
                1 => { // Orange LED (PD12)
                    ptr::write_volatile(GPIOD_ODR as *mut u32, _odr ^ (1 << 13));
                    println!("Orange LED toggled");
                }
                2 => { // Red LED (PE12)
                    ptr::write_volatile(GPIOD_ODR as *mut u32, _odr ^ (1 << 14));
                    println!("Red LED toggled");
                }
                3 => { // Blue LED (PF14)
                    ptr::write_volatile(GPIOD_ODR as *mut u32, _odr ^ (1 << 15));
                    println!("Blue LED toggled");
                }
                _ => {}
            }

            delay(8_000_000);
            current_led = (current_led + 1) % 4;

// for different logic uncomment the below code and comment the above line
            // blink_count += 1;
            // Change LED every 2 blinks
            // if blink_count % 2 == 0 {
            //     current_led = (current_led + 1) % 4;
            //     println!("Switching to next LED color");
            // }
        }
    }
}

fn delay(mut count: u32) {
    while count != 0 {
        unsafe { core::arch::asm!("nop"); }
        count -= 1;
    }
}

// same panicking *behavior* as `panic-probe` but doesn't print a panic message
// this prevents the panic message being printed *twice* when `defmt::panic` is invoked
#[defmt::panic_handler]
fn panic() -> ! {
    cortex_m::asm::udf()
}
