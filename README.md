# Pico Morse Code Project

Hello humans, I made this project to demostrate my first milestone in my Bare Metal Coding journey. I used an RPI Pico 2W along with an LED,
to demonstrate how we can blink it in a certain manner to communicate with *Morse Code*.

### NOTE: I have used the *Blinky* example from the https://github.com/rp-rs/rp-hal/tree/main/rp235x-hal-examples/src/bin and further modified its code to get this project running.

## Techincal Details

I have connected the +Ve terminal of the LED to GP 15 of the RPI Pico 2W and the -Ve terminal to GND.

<img width="4032" height="3024" alt="IMG_4590" src="https://github.com/user-attachments/assets/1eeea9d8-43a1-46ba-9ad6-ea1d515e0e48" />

## How does it work?

I have pre coded blinking patterns into the code for each individual alphabets, the code breaks each word into alphanbets and stores them into an array.
After than using a loop we loop over each letter and play it's specific blinking pattern on the LED.

## How to run it?

1) Download the GIT repo and download all necessary crates.
2) Connect the Pico in BOOTSEL model to your computer.
3) Inside the directory, run the command `cargo run --target thumbv8m.main-none-eabihf` in your terminal.
