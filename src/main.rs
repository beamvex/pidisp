use embedded_hal::blocking::spi::Write;
use embedded_hal::digital::v2::OutputPin;
use linux_embedded_hal::{Pin, Spidev};
use linux_embedded_hal::spidev::{SpiModeFlags, SpidevOptions};
use rppal::gpio::Gpio;
use std::error::Error;
use std::thread;
use std::time::Duration;
use log::info;

const DC_PIN: u8 = 24;    // Data/Command pin
const RST_PIN: u8 = 25;   // Reset pin
const BL_PIN: u8 = 18;    // Backlight pin
const CS_PIN: u8 = 8;     // Chip Select pin

struct MHS35Display {
    spi: Spidev,
    dc: Pin,
    rst: Pin,
    bl: Pin,
    cs: Pin,
}

impl MHS35Display {
    fn new() -> Result<Self, Box<dyn Error>> {
        let gpio = Gpio::new()?;
        
        // Initialize SPI
        let mut spi = Spidev::open("/dev/spidev0.0")?;
        let options = SpidevOptions::new()
            .bits_per_word(8)
            .max_speed_hz(32_000_000)
            .mode(SpiModeFlags::SPI_MODE_0)
            .build();
        spi.configure(&options)?;

        // Initialize GPIO pins
        let dc = Pin::new(DC_PIN.into());
        let rst = Pin::new(RST_PIN.into());
        let bl = Pin::new(BL_PIN.into());
        let cs = Pin::new(CS_PIN.into());

        Ok(MHS35Display { spi, dc, rst, bl, cs })
    }

    fn init(&mut self) -> Result<(), Box<dyn Error>> {
        // Hardware reset
        self.rst.set_high()?;
        thread::sleep(Duration::from_millis(10));
        self.rst.set_low()?;
        thread::sleep(Duration::from_millis(10));
        self.rst.set_high()?;
        thread::sleep(Duration::from_millis(120));

        // Initialize display
        self.write_command(0x11)?; // Sleep out
        thread::sleep(Duration::from_millis(120));

        // Basic display settings
        self.write_command(0x36)?; // Memory Access Control
        self.write_data(&[0x08])?;

        self.write_command(0x3A)?; // Interface Pixel Format
        self.write_data(&[0x55])?; // 16-bit color

        // Turn on display
        self.write_command(0x29)?; // Display ON

        // Enable backlight
        self.bl.set_high()?;

        Ok(())
    }

    fn write_command(&mut self, cmd: u8) -> Result<(), Box<dyn Error>> {
        self.dc.set_low()?;
        self.cs.set_low()?;
        self.spi.write(&[cmd])?;
        self.cs.set_high()?;
        Ok(())
    }

    fn write_data(&mut self, data: &[u8]) -> Result<(), Box<dyn Error>> {
        self.dc.set_high()?;
        self.cs.set_low()?;
        self.spi.write(data)?;
        self.cs.set_high()?;
        Ok(())
    }

    fn fill_screen(&mut self, color: u16) -> Result<(), Box<dyn Error>> {
        // Set address window to full screen
        self.write_command(0x2A)?; // Column address set
        self.write_data(&[0x00, 0x00, 0x01, 0x3F])?; // 0 to 319

        self.write_command(0x2B)?; // Row address set
        self.write_data(&[0x00, 0x00, 0x00, 0xEF])?; // 0 to 239

        self.write_command(0x2C)?; // Memory write

        // Fill with color
        let color_bytes = [(color >> 8) as u8, color as u8];
        for _ in 0..(320 * 240) {
            self.write_data(&color_bytes)?;
        }

        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    info!("Initializing MHS35 TFT Display...");

    let mut display = MHS35Display::new()?;
    display.init()?;

    info!("Display initialized successfully");

    // Fill screen with red color (16-bit RGB565 format)
    let red_color: u16 = 0xF800;
    display.fill_screen(red_color)?;
    info!("Screen filled with red color");

    thread::sleep(Duration::from_secs(2));

    // Fill screen with green color
    let green_color: u16 = 0x07E0;
    display.fill_screen(green_color)?;
    info!("Screen filled with green color");

    thread::sleep(Duration::from_secs(2));

    // Fill screen with blue color
    let blue_color: u16 = 0x001F;
    display.fill_screen(blue_color)?;
    info!("Screen filled with blue color");

    Ok(())
}
