use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let is_hc32f460 = env::var("CARGO_FEATURE_HC32F460").is_ok();
    let is_mcuboot = env::var("CARGO_FEATURE_MCUBOOT").is_ok();

    if !is_hc32f460 {
        panic!("No chip feature selected. Enable exactly one of: hc32f460");
    }

    let (flash_origin, flash_size) = if is_mcuboot {
        // slot0 starts at 0x8000 (32KB bootloader). The custom MCUBoot enforces
        // a minimum 0x800-byte image header. Firmware vector table begins at 0x8800.
        // Available firmware space: slot0 size (0x38000) minus header (0x800) = 0x37800.
        (0x0000_8800u32, 0x0003_7800u32)
    } else {
        (0x0000_0000u32, 512 * 1024u32)
    };
    // MCUBoot's MPU Region 2 marks 0x1FFF_8000..0x1FFF_80FF as read-only.
    // Start RAM at 0x1FFF_8100 to avoid the R/O zone.
    let ram_origin: u32 = if is_mcuboot { 0x1FFF_8100 } else { 0x1FFF_8000 };
    // HC32F460 contiguous SRAM layout (from user manual Table 8-2):
    //   SRAMH:  32KB  0x1FFF_8000 - 0x1FFF_FFFF
    //   SRAM1:  64KB  0x2000_0000 - 0x2000_FFFF
    //   SRAM2:  64KB  0x2001_0000 - 0x2001_FFFF
    //   SRAM3:  28KB  0x2002_0000 - 0x2002_6FFF  (ECC, DO NOT use as stack)
    // Ret_SRAM (4KB) is at 0x200F_0000 (non-contiguous, enabled separately).
    //
    // SRAM3 is ECC-protected and the SRAMC wait-cycle register must be
    // configured (>=1wait) before the region can be safely accessed. That
    // setup happens inside `rcc_init()` — which runs from `main()`, well
    // after cortex-m-rt has already started using the stack. Putting
    // `_stack_start` at the top of SRAM3 therefore causes every early
    // stack push (before rcc_init) to touch uninitialized ECC memory and
    // hard-fault. To avoid this class of bug, we simply exclude SRAM3 from
    // the linker RAM region so the stack lives in SRAMH/SRAM1/SRAM2 only.
    // 160 KiB of contiguous 0-wait RAM is more than enough for this app.
    let ram_end: u32 = 0x2002_0000;
    let ram_size: u32 = ram_end - ram_origin;

    // SRAM3 region — exposed as a separate MEMORY and a dedicated
    // `(NOLOAD)` output section so callers can opt specific statics
    // into SRAM3 via `#[link_section = ".sram3"]`. The section is
    // *not* placed via `INSERT AFTER .bss` — that would push
    // cortex-m-rt's `__ebss` into the SRAM3 range and cause the
    // `_start` bss-zeroing loop to run before `osal::sram3::init()`
    // has powered SRAM3 up / primed its ECC tags, which on this part
    // would NMI the core at first-word-zero. By leaving the section
    // standalone, cortex-m-rt keeps its zeroing range confined to the
    // main RAM region, and the SRAM3 consumer is responsible for
    // zero-filling + ECC bring-up at the top of `main()`.
    let sram3_origin: u32 = 0x2002_0000;
    let sram3_length: u32 = 28 * 1024;

    let memory_x = format!(
        "MEMORY\n\
         {{\n\
         \x20   FLASH : ORIGIN = 0x{flash_origin:08X}, LENGTH = {flash_size}\n\
         \x20   RAM   : ORIGIN = 0x{ram_origin:08X}, LENGTH = {ram_size}\n\
         \x20   SRAM3 : ORIGIN = 0x{sram3_origin:08X}, LENGTH = {sram3_length}\n\
         }}\n\
         \n\
         SECTIONS\n\
         {{\n\
         \x20   .sram3 (NOLOAD) : ALIGN(4)\n\
         \x20   {{\n\
         \x20       __sram3_start = .;\n\
         \x20       *(.sram3 .sram3.*)\n\
         \x20       . = ALIGN(4);\n\
         \x20       __sram3_end = .;\n\
         \x20   }} > SRAM3\n\
         }} INSERT AFTER .uninit;\n"
    );
    fs::write(out_dir.join("memory.x"), memory_x).unwrap();
    println!("cargo:rustc-link-search={}", out_dir.display());

    println!("cargo:rustc-cfg=usart");
    println!("cargo:rustc-cfg=spi");
    println!("cargo:rustc-cfg=i2c");
    println!("cargo:rustc-cfg=dma");
    println!("cargo:rustc-cfg=i2s");
    println!("cargo:rustc-cfg=flash_peripheral");
    println!("cargo:rustc-cfg=timera");
    println!("cargo:rustc-cfg=wdt");
    println!("cargo:rustc-cfg=trng");
    println!("cargo:rustc-cfg=exti");
    println!("cargo:rustc-cfg=adc");
    println!("cargo:rustc-cfg=hc32f460");
    println!("cargo:rerun-if-changed=build.rs");

    println!("cargo::rustc-check-cfg=cfg(hc32f460)");
    println!("cargo::rustc-check-cfg=cfg(usart)");
    println!("cargo::rustc-check-cfg=cfg(spi)");
    println!("cargo::rustc-check-cfg=cfg(i2c)");
    println!("cargo::rustc-check-cfg=cfg(dma)");
    println!("cargo::rustc-check-cfg=cfg(i2s)");
    println!("cargo::rustc-check-cfg=cfg(flash_peripheral)");
    println!("cargo::rustc-check-cfg=cfg(timera)");
    println!("cargo::rustc-check-cfg=cfg(wdt)");
    println!("cargo::rustc-check-cfg=cfg(trng)");
    println!("cargo::rustc-check-cfg=cfg(exti)");
    println!("cargo::rustc-check-cfg=cfg(adc)");
}
