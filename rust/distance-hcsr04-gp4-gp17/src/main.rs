use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use embedded_hal::digital::{InputPin, OutputPin};
use gpio_cdev::{Chip, LineRequestFlags};
use linux_embedded_hal::CdevPin;

const TRIG_PIN: u32 = 4;
const ECHO_PIN: u32 = 17;

const START_TIMEOUT: Duration = Duration::from_millis(50);
const ECHO_TIMEOUT: Duration = Duration::from_millis(50);
const LOOP_DELAY: Duration = Duration::from_millis(300);

fn main() -> Result<()> {
    let mut chip = Chip::new("/dev/gpiochip0").context("opening /dev/gpiochip0")?;

    let trig_line = chip.get_line(TRIG_PIN).context("getting TRIG line")?;
    let trig_handle = trig_line
        .request(LineRequestFlags::OUTPUT, 0, "hcsr04-trigger")
        .context("requesting TRIG line as output")?;
    let mut trig = CdevPin::new(trig_handle).context("wrapping TRIG pin")?;

    let echo_line = chip.get_line(ECHO_PIN).context("getting ECHO line")?;
    let echo_handle = echo_line
        .request(LineRequestFlags::INPUT, 0, "hcsr04-echo")
        .context("requesting ECHO line as input")?;
    let mut echo = CdevPin::new(echo_handle).context("wrapping ECHO pin")?;

    trig.set_low().context("setting TRIG low")?;
    thread::sleep(Duration::from_secs(2));

    println!("HC-SR04 started: TRIG=GP{TRIG_PIN}, ECHO=GP{ECHO_PIN}");

    loop {
        match measure_distance_cm(&mut trig, &mut echo) {
            Ok(distance_cm) => println!("Distance: {distance_cm:.2} cm"),
            Err(err) => eprintln!("Measurement error: {err:#}"),
        }

        thread::sleep(LOOP_DELAY);
    }
}

fn measure_distance_cm(trig: &mut CdevPin, echo: &mut CdevPin) -> Result<f64> {
    trig.set_low().context("setting TRIG low before pulse")?;
    thread::sleep(Duration::from_micros(2));

    trig.set_high().context("setting TRIG high")?;
    thread::sleep(Duration::from_micros(10));
    trig.set_low().context("setting TRIG low after pulse")?;

    wait_for_level(echo, true, START_TIMEOUT).context("waiting for ECHO high")?;
    let pulse_start = Instant::now();

    wait_for_level(echo, false, ECHO_TIMEOUT).context("waiting for ECHO low")?;
    let pulse_duration = pulse_start.elapsed();

    let distance_cm = pulse_duration.as_secs_f64() * 17150.0;
    Ok(distance_cm)
}

fn wait_for_level(pin: &mut CdevPin, high: bool, timeout: Duration) -> Result<()> {
    let start = Instant::now();

    loop {
        let matches = if high {
            pin.is_high().context("reading pin level")?
        } else {
            pin.is_low().context("reading pin level")?
        };

        if matches {
            return Ok(());
        }

        if start.elapsed() >= timeout {
            anyhow::bail!("timed out after {} ms", timeout.as_millis());
        }

        thread::sleep(Duration::from_micros(50));
    }
}
