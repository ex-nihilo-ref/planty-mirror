#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_unopt_stack_frames)]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::Level::Low;
use esp_hal::gpio::{Output, OutputConfig};
use esp_hal::i2c::master::Config;
use esp_hal::i2c::master::I2c;
use esp_hal::sdmmc::{SdHostController, SlotConfig};
use esp_hal::time::Rate;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::uart::Uart;
use log::info;

extern crate alloc;

esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_unopt_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // let mut validator = Validator::new(MACHINE);

    esp_println::logger::init_logger_from_env();
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 8176);
    esp_alloc::psram_allocator!(peripherals.PSRAM, esp_hal::psram);

    // These GPIO pins are in use by some feature of the module and should not be used.
    #[allow(clippy::no_effect_underscore_binding)]
    {
        let _gpio26 = peripherals.GPIO26;
        let _gpio27 = peripherals.GPIO27;
        let _gpio28 = peripherals.GPIO28;
        let _gpio30 = peripherals.GPIO30;
        let _gpio31 = peripherals.GPIO31;
        let _gpio32 = peripherals.GPIO32;
    }
    // The following pins are used to bootstrap the chip. They are available
    // for use, but check the datasheet of the module for more information on them.
    // let _gpio36 = peripherals.GPIO36;
    // let _gpio37 = peripherals.GPIO37;
    // let _gpio38 = peripherals.GPIO38;
    // let _gpio39 = peripherals.GPIO39;
    // let _gpio40 = peripherals.GPIO40;
    // let _gpio60 = peripherals.GPIO60;
    // let _gpio61 = peripherals.GPIO61;

    let _i2c0 = I2c::new(
        peripherals.I2C0,
        Config::default().with_frequency(Rate::from_khz(400)),
    )
    .unwrap()
    .with_sda(peripherals.GPIO0)
    .with_scl(peripherals.GPIO1)
    .into_async();

    let _m0_step = Output::new(peripherals.GPIO4, Low, OutputConfig::default());
    let _m1_step = Output::new(peripherals.GPIO5, Low, OutputConfig::default());
    let _m2_step = Output::new(peripherals.GPIO6, Low, OutputConfig::default());
    let _m3_step = Output::new(peripherals.GPIO7, Low, OutputConfig::default());

    let _led = Output::new(peripherals.GPIO60, Low, OutputConfig::default());

    let _uart1 = Uart::new(peripherals.UART1, Default::default())
        .unwrap()
        .with_rx(peripherals.GPIO10)
        .with_tx(peripherals.GPIO11)
        .into_async();

    let _i2c_cam = I2c::new(
        peripherals.I2C1,
        Config::default().with_frequency(Rate::from_khz(400)),
    )
    .unwrap()
    .with_sda(peripherals.GPIO43)
    .with_scl(peripherals.GPIO42)
    .into_async();

    let _wifi_controller =
        esp_radio::wifi::WifiController::new(peripherals.WIFI, Default::default())
            .expect("Failed to initialize Wi-Fi controller");
    let _wifi_interface = esp_radio::wifi::Interface::station();

    // TODO: Spawn some tasks
    let _ = spawner;

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);
    info!("Embassy initialized!");

    loop {
        info!("Hello world!");
        Timer::after(Duration::from_secs(1)).await;
    }
}
