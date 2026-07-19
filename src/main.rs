#![no_std]
#![no_main]

// Ensure we halt the program on panic (if we don't mention this crate it won't
// be linked)
use panic_halt as _;

// Alias for our HAL crate
use rp235x_hal as hal;

// Some things we need
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

/// Tell the Boot ROM about our application
#[link_section = ".start_block"]
#[used]
pub static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

/// External high-speed crystal on the Raspberry Pi Pico 2 board is 12 MHz.
/// Adjust if your board has a different frequency
const XTAL_FREQ_HZ: u32 = 12_000_000u32;

/// Entry point to our bare-metal application.
///
/// The `#[hal::entry]` macro ensures the Cortex-M start-up code calls this function
/// as soon as all global variables and the spinlock are initialised.
///
/// The function configures the rp235x peripherals, then toggles a GPIO pin in
/// an infinite loop. If there is an LED connected to that pin, it will blink.

pub enum Alphabets {
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z
}

#[hal::entry]
fn main() -> ! {
    // Grab our singleton objects
    let mut pac = hal::pac::Peripherals::take().unwrap();

    // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    // Configure the clocks
    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .unwrap();

    let mut timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);

    // The single-cycle I/O block controls our GPIO pins
    let sio = hal::Sio::new(pac.SIO);

    // Set the pins to their default state
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // Configure GPIO25 as an output
    let mut led_pin = pins.gpio15.into_push_pull_output();

    let mut blink = |high_ms: u32, low_ms: u32| {
        led_pin.set_high().unwrap();
        timer.delay_ms(high_ms);
        led_pin.set_low().unwrap();
        timer.delay_ms(low_ms);
    };

    const DOT: u32 = 200;
    const DASH: u32 = 600;
    const GAP: u32 = 200;
    const END_GAP: u32 = 600;

    loop {
        // Hello World Message!
        let message = [Alphabets::H, Alphabets::E, Alphabets::L, Alphabets::L, Alphabets::O, Alphabets::W, Alphabets::O, Alphabets::R, Alphabets::L, Alphabets::D];

        for current_letter in message {
            match current_letter {
                Alphabets::A => { blink(DOT, GAP); blink(DASH, END_GAP); }
                Alphabets::B => { blink(DASH, GAP); blink(DOT, GAP); blink(DOT, GAP); blink(DOT, END_GAP); }
                Alphabets::C => { blink(DASH, GAP); blink(DOT, GAP); blink(DASH, GAP); blink(DOT, END_GAP); }
                Alphabets::D => { blink(DASH, GAP); blink(DOT, GAP); blink(DOT, END_GAP); }
                Alphabets::E => { blink(DOT, END_GAP); }
                Alphabets::F => { blink(DOT, GAP); blink(DOT, GAP); blink(DASH, GAP); blink(DOT, END_GAP); }
                Alphabets::G => { blink(DASH, GAP); blink(DASH, GAP); blink(DOT, END_GAP); }
                Alphabets::H => { blink(DOT, GAP); blink(DOT, GAP); blink(DOT, GAP); blink(DOT, END_GAP); }
                Alphabets::I => { blink(DOT, GAP); blink(DOT, END_GAP); }
                Alphabets::J => { blink(DOT, GAP); blink(DASH, GAP); blink(DASH, GAP); blink(DASH, END_GAP); }
                Alphabets::K => { blink(DASH, GAP); blink(DOT, GAP); blink(DASH, END_GAP); }
                Alphabets::L => { blink(DOT, GAP); blink(DASH, GAP); blink(DOT, GAP); blink(DOT, END_GAP); }
                Alphabets::M => { blink(DASH, GAP); blink(DASH, END_GAP); }
                Alphabets::N => { blink(DASH, GAP); blink(DOT, END_GAP); }
                Alphabets::O => { blink(DASH, GAP); blink(DASH, GAP); blink(DASH, END_GAP); }
                Alphabets::P => { blink(DOT, GAP); blink(DASH, GAP); blink(DASH, GAP); blink(DOT, END_GAP); }
                Alphabets::Q => { blink(DASH, GAP); blink(DASH, GAP); blink(DOT, GAP); blink(DASH, END_GAP); }
                Alphabets::R => { blink(DOT, GAP); blink(DASH, GAP); blink(DOT, END_GAP); }
                Alphabets::S => { blink(DOT, GAP); blink(DOT, GAP); blink(DOT, END_GAP); }
                Alphabets::T => { blink(DASH, END_GAP); }
                Alphabets::U => { blink(DOT, GAP); blink(DOT, GAP); blink(DASH, END_GAP); }
                Alphabets::V => { blink(DOT, GAP); blink(DOT, GAP); blink(DOT, GAP); blink(DASH, END_GAP); }
                Alphabets::W => { blink(DOT, GAP); blink(DASH, GAP); blink(DASH, END_GAP); }
                Alphabets::X => { blink(DASH, GAP); blink(DOT, GAP); blink(DOT, GAP); blink(DASH, END_GAP); }
                Alphabets::Y => { blink(DASH, GAP); blink(DOT, GAP); blink(DASH, GAP); blink(DASH, END_GAP); }
                Alphabets::Z => { blink(DASH, GAP); blink(DASH, GAP); blink(DOT, GAP); blink(DOT, END_GAP); }
            }
        }
    }
}

/// Program metadata for `picotool info`
#[link_section = ".bi_entries"]
#[used]
pub static PICOTOOL_ENTRIES: [hal::binary_info::EntryAddr; 5] = [
    hal::binary_info::rp_cargo_bin_name!(),
    hal::binary_info::rp_cargo_version!(),
    hal::binary_info::rp_program_description!(c"Pico Morse"),
    hal::binary_info::rp_cargo_homepage_url!(),
    hal::binary_info::rp_program_build_attribute!(),
];

// End of file
