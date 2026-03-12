use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use embedded_hal::digital::OutputPin;
use gpio_cdev::{Chip, LineRequestFlags};
use linux_embedded_hal::CdevPin;

fn main() -> Result<()> {
    let mut chip = Chip::new("/dev/gpiochip0").context("opening /dev/gpiochip0")?;
    let line = chip.get_line(17).context("getting GPIO17 line")?;
    let handle = line
        .request(LineRequestFlags::OUTPUT, 0, "blink-basic-gp17")
        .context("requesting GPIO17 as output")?;

    let mut led = CdevPin::new(handle).context("wrapping GPIO17 as CdevPin")?;

    loop {
        led.set_high().context("setting GPIO17 high")?;
        thread::sleep(Duration::from_millis(500));

        led.set_low().context("setting GPIO17 low")?;
        thread::sleep(Duration::from_millis(500));
    }
}
