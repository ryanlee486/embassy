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
        (0x0000_8000u32, 224 * 1024u32)
    } else {
        (0x0000_0000u32, 512 * 1024u32)
    };
    let ram_origin: u32 = 0x1FFF_8000;
    let ram_size: u32 = 192 * 1024;

    let memory_x = format!(
        "MEMORY\n{{\n    FLASH : ORIGIN = 0x{flash_origin:08X}, LENGTH = {flash_size}\n    RAM   : ORIGIN = 0x{ram_origin:08X}, LENGTH = {ram_size}\n}}\n"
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
