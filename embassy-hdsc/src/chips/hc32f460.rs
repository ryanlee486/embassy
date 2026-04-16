embassy_hal_internal::peripherals! {
    PA0, PA1, PA2, PA3, PA4, PA5, PA6, PA7,
    PA8, PA9, PA10, PA11, PA12, PA13, PA14, PA15,
    PB0, PB1, PB2, PB3, PB4, PB5, PB6, PB7,
    PB8, PB9, PB10, PB11, PB12, PB13, PB14, PB15,
    PC0, PC1, PC2, PC3, PC4, PC5, PC6, PC7,
    PC8, PC9, PC10, PC11, PC12, PC13, PC14, PC15,
    PD0, PD1, PD2, PD3, PD4, PD5, PD6, PD7,
    PD8, PD9, PD10, PD11, PD12, PD13, PD14, PD15,
    PE0, PE1, PE2, PE3, PE4, PE5, PE6, PE7,
    PE8, PE9, PE10, PE11, PE12, PE13, PE14, PE15,
    PH0, PH1, PH2,

    USART1, USART2, USART3, USART4,
    SPI1, SPI3,
    I2C1, I2C3,
    I2S1, I2S2, I2S3, I2S4,

    DMA1_CH0, DMA1_CH1, DMA1_CH2, DMA1_CH3,
    DMA2_CH0, DMA2_CH1, DMA2_CH2, DMA2_CH3,

    TIMERA1, TIMERA2, TIMERA3, TIMERA4, TIMERA5, TIMERA6,

    RTC,
    RNG,
    FLASH,
    WDT,
    SWDT,
    ADC1, ADC2,
    CRC,
}

embassy_hal_internal::interrupt_mod!(
    INT000, INT001, INT002, INT003, INT004, INT005, INT006, INT007,
    INT008, INT009, INT010, INT011, INT012, INT013, INT014, INT015,
    INT016, INT017, INT018, INT019, INT020, INT021, INT022, INT023,
    INT024, INT025, INT026, INT027, INT028, INT029, INT030, INT031,
    INT032, INT033, INT034, INT035, INT036, INT037, INT038, INT039,
    INT040, INT041, INT042, INT043, INT044, INT045, INT046, INT047,
    INT048, INT049, INT050, INT051, INT052, INT053, INT054, INT055,
    INT056, INT057, INT058, INT059, INT060, INT061, INT062, INT063,
    INT064, INT065, INT066, INT067, INT068, INT069, INT070, INT071,
    INT072, INT073, INT074, INT075, INT076, INT077, INT078, INT079,
    INT080, INT081, INT082, INT083, INT084, INT085, INT086, INT087,
    INT088, INT089, INT090, INT091, INT092, INT093, INT094, INT095,
    INT096, INT097, INT098, INT099, INT100, INT101, INT102, INT103,
    INT104, INT105, INT106, INT107, INT108, INT109, INT110, INT111,
    INT112, INT113, INT114, INT115, INT116, INT117, INT118, INT119,
    INT120, INT121, INT122, INT123, INT124, INT125, INT126, INT127,
    INT128, INT129, INT130, INT131, INT132, INT133, INT134, INT135,
    INT136, INT137, INT138, INT139, INT140, INT141, INT142,
);

pub fn init(config: crate::Config) -> Peripherals {
    let p = Peripherals::take();

    crate::rcc::init(config.rcc);

    // Release JTAG debug pins (JTDO, TRST, JTDI) for GPIO use.
    // PSPCR is at PORT_BASE + 0x3F4; clear bottom 5 bits.
    unsafe {
        crate::gpio::gpio_unlock_raw();
        const PSPCR: *mut u16 = (0x4005_3800 + 0x3F4) as *mut u16;
        let val = core::ptr::read_volatile(PSPCR);
        core::ptr::write_volatile(PSPCR, val & !0x1F);
        crate::gpio::gpio_lock_raw();
    }

    crate::intc::clear_all();

    #[cfg(dma)]
    crate::dma::init();

    #[cfg(feature = "time-driver-timera1")]
    crate::time_driver::init();

    unsafe { cortex_m::interrupt::enable() };

    p
}
