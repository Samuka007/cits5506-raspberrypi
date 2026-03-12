use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use embedded_hal::digital::OutputPin;
use gpio_cdev::{Chip, LineRequestFlags};
use linux_embedded_hal::CdevPin;

const UNIT_MS: u64 = 200;
const MESSAGE: &str = "RUST PI LAB READY";

fn main() -> Result<()> {
    let mut chip = Chip::new("/dev/gpiochip0").context("opening /dev/gpiochip0")?;
    let line = chip.get_line(17).context("getting GPIO17 line")?;
    let handle = line
        .request(LineRequestFlags::OUTPUT, 0, "blink-gp17")
        .context("requesting GPIO17 as output")?;

    let mut led = CdevPin::new(handle).context("wrapping GPIO17 as CdevPin")?;

    loop {
        blink_message(&mut led, MESSAGE)?;
        sleep_units(7);
    }
}

fn blink_message(led: &mut CdevPin, message: &str) -> Result<()> {
    let words: Vec<&str> = message.split_whitespace().collect();

    for (word_idx, word) in words.iter().enumerate() {
        let letters: Vec<char> = word.chars().collect();

        for (letter_idx, letter) in letters.iter().enumerate() {
            let code = morse_code(*letter)
                .with_context(|| format!("unsupported Morse character: {letter}"))?;
            let symbols: Vec<char> = code.chars().collect();

            for (symbol_idx, symbol) in symbols.iter().enumerate() {
                flash_symbol(led, *symbol)?;

                if symbol_idx + 1 < symbols.len() {
                    sleep_units(1);
                }
            }

            if letter_idx + 1 < letters.len() {
                sleep_units(3);
            }
        }

        if word_idx + 1 < words.len() {
            sleep_units(7);
        }
    }

    Ok(())
}

fn flash_symbol(led: &mut CdevPin, symbol: char) -> Result<()> {
    let on_units = match symbol {
        '.' => 1,
        '-' => 3,
        other => anyhow::bail!("invalid Morse symbol: {other}"),
    };

    led.set_high().context("setting GPIO17 high")?;
    sleep_units(on_units);
    led.set_low().context("setting GPIO17 low")?;

    Ok(())
}

fn sleep_units(units: u64) {
    thread::sleep(Duration::from_millis(UNIT_MS * units));
}

fn morse_code(ch: char) -> Option<&'static str> {
    match ch.to_ascii_uppercase() {
        'A' => Some(".-"),
        'B' => Some("-..."),
        'C' => Some("-.-."),
        'D' => Some("-.."),
        'E' => Some("."),
        'F' => Some("..-."),
        'G' => Some("--."),
        'H' => Some("...."),
        'I' => Some(".."),
        'J' => Some(".---"),
        'K' => Some("-.-"),
        'L' => Some(".-.."),
        'M' => Some("--"),
        'N' => Some("-."),
        'O' => Some("---"),
        'P' => Some(".--."),
        'Q' => Some("--.-"),
        'R' => Some(".-."),
        'S' => Some("..."),
        'T' => Some("-"),
        'U' => Some("..-"),
        'V' => Some("...-"),
        'W' => Some(".--"),
        'X' => Some("-..-"),
        'Y' => Some("-.--"),
        'Z' => Some("--.."),
        '0' => Some("-----"),
        '1' => Some(".----"),
        '2' => Some("..---"),
        '3' => Some("...--"),
        '4' => Some("....-"),
        '5' => Some("....."),
        '6' => Some("-...."),
        '7' => Some("--..."),
        '8' => Some("---.."),
        '9' => Some("----."),
        _ => None,
    }
}
