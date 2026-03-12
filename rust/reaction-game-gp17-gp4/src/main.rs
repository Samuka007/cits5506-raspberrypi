use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use embedded_hal::digital::{InputPin, OutputPin};
use gpio_cdev::{Chip, LineRequestFlags};
use linux_embedded_hal::CdevPin;
use rand::Rng;

const LED_PIN: u32 = 17;
const BUTTON_PIN: u32 = 4;

fn main() -> Result<()> {
    let mut chip = Chip::new("/dev/gpiochip0").context("opening /dev/gpiochip0")?;

    let led_line = chip.get_line(LED_PIN).context("getting LED line")?;
    let led_handle = led_line
        .request(LineRequestFlags::OUTPUT, 0, "reaction-game-led")
        .context("requesting LED line as output")?;
    let mut led = CdevPin::new(led_handle).context("wrapping LED pin")?;

    let button_line = chip.get_line(BUTTON_PIN).context("getting button line")?;
    let button_handle = button_line
        .request(LineRequestFlags::INPUT, 0, "reaction-game-button")
        .context("requesting button line as input")?;
    let mut button = CdevPin::new(button_handle).context("wrapping button pin")?;

    let mut rng = rand::thread_rng();
    println!("Reaction game started: LED=GP{LED_PIN}, button=GP{BUTTON_PIN}");

    loop {
        led.set_low().context("setting LED low")?;
        let delay_seconds = rng.gen_range(1..=10);
        thread::sleep(Duration::from_secs(delay_seconds));

        led.set_high().context("setting LED high")?;
        let start = Instant::now();

        wait_for_button_press(&mut button)?;

        let reaction = start.elapsed();
        led.set_low().context("setting LED low after press")?;

        println!(
            "Reaction time: {:.3} s ({} ms)",
            reaction.as_secs_f64(),
            reaction.as_millis()
        );
    }
}

fn wait_for_button_press(button: &mut CdevPin) -> Result<()> {
    loop {
        if button.is_low().context("reading button state")? {
            thread::sleep(Duration::from_millis(25));
            if button
                .is_low()
                .context("reading button state during debounce")?
            {
                while button
                    .is_low()
                    .context("waiting for button release after press")?
                {
                    thread::sleep(Duration::from_millis(5));
                }
                return Ok(());
            }
        }

        thread::sleep(Duration::from_millis(2));
    }
}
