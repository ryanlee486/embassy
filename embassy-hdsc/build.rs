use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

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

    if env::var("CARGO_FEATURE_STATIC_CONFIG").is_ok() {
        generate_static_config(&out_dir);
    }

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

const PCLK1_HZ: u32 = 96_000_000;
const PCLK3_HZ: u32 = 48_000_000;
const UPLL_P_HZ: u32 = 32_000_000;

#[derive(Default)]
struct BoardToml {
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

impl BoardToml {
    fn load(path: &Path) -> Self {
        let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let mut out = BoardToml::default();
        let mut current = String::new();

        for (lineno, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
                current = name.trim().to_ascii_lowercase();
                out.sections.entry(current.clone()).or_default();
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                panic!("{}:{}: expected key = value", path.display(), lineno + 1);
            };
            if current.is_empty() {
                panic!("{}:{}: key outside section", path.display(), lineno + 1);
            }
            out.sections
                .entry(current.clone())
                .or_default()
                .insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
        }

        out
    }

    fn section(&self, name: &str) -> Option<&BTreeMap<String, String>> {
        self.sections.get(&name.to_ascii_lowercase())
    }
}

fn generate_static_config(out_dir: &Path) {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let config_path = env::var("HDSC_BOARD_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest_dir.join("boards/hc32f460-c1.toml"));
    let config_path = if config_path.is_absolute() {
        config_path
    } else {
        manifest_dir.join(config_path)
    };

    println!("cargo:rerun-if-env-changed=HDSC_BOARD_CONFIG");
    println!("cargo:rerun-if-changed={}", config_path.display());

    let board = BoardToml::load(&config_path);
    let mut code = String::new();
    code.push_str("// Generated by embassy-hdsc/build.rs. Do not edit.\n");
    code.push_str(&format!(
        "pub const CONFIG_SOURCE: &str = {:?};\n",
        config_path.display().to_string()
    ));
    code.push_str(&format!("pub const PCLK1_HZ: u32 = {PCLK1_HZ};\n"));
    code.push_str(&format!("pub const PCLK3_HZ: u32 = {PCLK3_HZ};\n"));
    code.push_str(&format!("pub const UPLL_P_HZ: u32 = {UPLL_P_HZ};\n"));

    for name in ["USART1", "USART2", "USART4"] {
        if let Some(sec) = board.section(&format!("usart.{name}")) {
            emit_usart(&mut code, name, sec);
        }
    }
    for name in ["SPI1"] {
        if let Some(sec) = board.section(&format!("spi.{name}")) {
            emit_spi(&mut code, name, sec);
        }
    }
    for name in ["I2C1", "I2C3"] {
        if let Some(sec) = board.section(&format!("i2c.{name}")) {
            emit_i2c(&mut code, name, sec);
        }
    }
    for name in ["I2S3"] {
        if let Some(sec) = board.section(&format!("i2s.{name}")) {
            emit_i2s(&mut code, name, sec);
        }
    }

    fs::write(out_dir.join("hdsc_board_config.rs"), code).unwrap();
}

fn emit_usart(code: &mut String, name: &str, sec: &BTreeMap<String, String>) {
    let mod_name = name.to_ascii_lowercase();
    let enabled = bool_value(sec, "enabled", true);
    code.push_str(&format!("\npub mod {mod_name} {{\n"));
    code.push_str(&format!("    pub const ENABLED: bool = {enabled};\n"));
    if enabled {
        let tx = string_value(sec, "tx");
        let rx = string_value(sec, "rx");
        let baud = u32_value(sec, "baud");
        let (psc, brr) = usart_baud_regs(PCLK1_HZ, baud);
        let tx_af = usart_af(name, tx, true);
        let rx_af = usart_af(name, rx, false);
        let irq = u32_value(sec, "rx_irq_priority");
        emit_pin(code, "TX", tx, pin_pcr("alternate_push_pull"), tx_af);
        emit_pin(code, "RX", rx, pin_pcr("alternate_push_pull"), rx_af);
        code.push_str(&format!("    pub const BAUD: u32 = {baud};\n"));
        code.push_str(&format!("    pub const PR: u32 = 0x{psc:08X};\n"));
        code.push_str(&format!("    pub const BRR: u32 = 0x{brr:08X};\n"));
        code.push_str("    pub const CR1: u32 = 0xA000802C;\n");
        code.push_str("    pub const CR2: u32 = 0x00000000;\n");
        code.push_str("    pub const CR3: u32 = 0x00000000;\n");
        code.push_str(&format!("    pub const RX_IRQ_PRIORITY: u8 = 0x{irq:02X};\n"));
    }
    code.push_str("}\n");
}

fn emit_spi(code: &mut String, name: &str, sec: &BTreeMap<String, String>) {
    let mod_name = name.to_ascii_lowercase();
    let enabled = bool_value(sec, "enabled", true);
    code.push_str(&format!("\npub mod {mod_name} {{\n"));
    code.push_str(&format!("    pub const ENABLED: bool = {enabled};\n"));
    if enabled {
        let sck = string_value(sec, "sck");
        let mosi = string_value(sec, "mosi");
        let miso = string_value(sec, "miso");
        let cs = string_value(sec, "cs");
        let frequency = u32_value(sec, "frequency_hz");
        let mode = u32_value(sec, "mode");
        let mbr = spi_mbr(PCLK1_HZ, frequency);
        let cfg2 = ((mbr as u32) << 2) | (0x4 << 8) | spi_mode_bits(mode);
        emit_pin(code, "SCK", sck, pin_pcr("spi_alt"), spi_af(name, sck, "sck"));
        emit_pin(code, "MOSI", mosi, pin_pcr("spi_alt"), spi_af(name, mosi, "mosi"));
        emit_pin(
            code,
            "MISO",
            miso,
            pin_pcr("alternate_pullup"),
            spi_af(name, miso, "miso"),
        );
        emit_pin(code, "CS", cs, pin_pcr("output_high"), 0);
        code.push_str(&format!("    pub const FREQUENCY_HZ: u32 = {frequency};\n"));
        code.push_str("    pub const CFG1: u32 = 0x00000010;\n");
        code.push_str(&format!("    pub const CFG2: u32 = 0x{cfg2:08X};\n"));
        code.push_str("    pub const CR1_INIT: u32 = 0x00000008;\n");
        code.push_str(&format!(
            "    pub const TX_DMA_CH: u8 = {};\n",
            dma_global_ch(string_value(sec, "tx_dma"))
        ));
        code.push_str(&format!(
            "    pub const RX_DMA_CH: u8 = {};\n",
            dma_global_ch(string_value(sec, "rx_dma"))
        ));
        code.push_str("    pub const TX_DMA_SOURCE: u32 = 300;\n");
        code.push_str("    pub const RX_DMA_SOURCE: u32 = 299;\n");
    }
    code.push_str("}\n");
}

fn emit_i2c(code: &mut String, name: &str, sec: &BTreeMap<String, String>) {
    let mod_name = name.to_ascii_lowercase();
    let enabled = bool_value(sec, "enabled", true);
    code.push_str(&format!("\npub mod {mod_name} {{\n"));
    code.push_str(&format!("    pub const ENABLED: bool = {enabled};\n"));
    if enabled {
        let scl = string_value(sec, "scl");
        let sda = string_value(sec, "sda");
        let frequency = u32_value(sec, "frequency_hz");
        let ccr = i2c_ccr(PCLK3_HZ, frequency);
        let irq = u32_value(sec, "irq_priority");
        emit_pin(code, "SCL", scl, pin_pcr("i2c_alternate"), i2c_af(name, scl, "scl"));
        emit_pin(code, "SDA", sda, pin_pcr("i2c_alternate"), i2c_af(name, sda, "sda"));
        code.push_str(&format!("    pub const FREQUENCY_HZ: u32 = {frequency};\n"));
        code.push_str(&format!("    pub const CCR: u32 = 0x{ccr:08X};\n"));
        code.push_str("    pub const FLTR: u32 = 0x00000030;\n");
        code.push_str("    pub const CR1_READY: u32 = 0x00000040;\n");
        code.push_str("    pub const CR3: u32 = 0x00000006;\n");
        code.push_str(&format!("    pub const IRQ_PRIORITY: u8 = 0x{irq:02X};\n"));
        code.push_str(&format!(
            "    pub const BUS_RECOVERY: bool = {};\n",
            bool_value(sec, "bus_recovery", true)
        ));
    }
    code.push_str("}\n");
}

fn emit_i2s(code: &mut String, name: &str, sec: &BTreeMap<String, String>) {
    let mod_name = name.to_ascii_lowercase();
    let enabled = bool_value(sec, "enabled", true);
    code.push_str(&format!("\npub mod {mod_name} {{\n"));
    code.push_str(&format!("    pub const ENABLED: bool = {enabled};\n"));
    if enabled {
        let mclk = string_value(sec, "mclk");
        let ck = string_value(sec, "ck");
        let ws = string_value(sec, "ws");
        let sd = string_value(sec, "sd");
        let sample_rate = u32_value(sec, "sample_rate");
        let data_bits = u32_value(sec, "data_length");
        let bit_clk = sample_rate * 2 * data_bits;
        let (i2sdiv, odd) = i2s_clk_div(UPLL_P_HZ, bit_clk);
        let cfgr = i2s_cfgr(sec);
        let ctrl = 0x0004_0000 | ((odd as u32) << 6) | (1 << 7) | (2 << 8);
        emit_pin(code, "MCLK", mclk, i2s_pcr(mclk), i2s_af(name, mclk, "mclk"));
        emit_pin(code, "CK", ck, i2s_pcr(ck), i2s_af(name, ck, "ck"));
        emit_pin(code, "WS", ws, i2s_pcr(ws), i2s_af(name, ws, "ws"));
        emit_pin(code, "SD", sd, i2s_pcr(sd), i2s_af(name, sd, "sd"));
        code.push_str(&format!("    pub const SAMPLE_RATE: u32 = {sample_rate};\n"));
        code.push_str("    pub const CKSEL: u32 = 0x0000000B;\n");
        code.push_str(&format!("    pub const CFGR: u32 = 0x{cfgr:08X};\n"));
        code.push_str(&format!("    pub const PR: u32 = 0x{i2sdiv:08X};\n"));
        code.push_str(&format!("    pub const CTRL_INIT: u32 = 0x{ctrl:08X};\n"));
        code.push_str(&format!(
            "    pub const TX_DMA_CH: u8 = {};\n",
            dma_global_ch(string_value(sec, "tx_dma"))
        ));
        code.push_str("    pub const TX_DMA_SOURCE: u32 = 406;\n");
    }
    code.push_str("}\n");
}

fn emit_pin(code: &mut String, name: &str, pin: &str, pcr: u16, pfsr: u8) {
    let (port_idx, pin_num) = parse_pin(pin);
    code.push_str(&format!("    pub const {name}_PORT: u8 = {port_idx};\n"));
    code.push_str(&format!("    pub const {name}_PIN: u8 = {pin_num};\n"));
    code.push_str(&format!("    pub const {name}_PCR: u16 = 0x{pcr:04X};\n"));
    code.push_str(&format!("    pub const {name}_PFSR: u16 = 0x{pfsr:04X};\n"));
}

fn bool_value(sec: &BTreeMap<String, String>, key: &str, default: bool) -> bool {
    sec.get(key)
        .map(|v| match v.as_str() {
            "true" => true,
            "false" => false,
            _ => panic!("invalid bool for {key}: {v}"),
        })
        .unwrap_or(default)
}

fn string_value<'a>(sec: &'a BTreeMap<String, String>, key: &str) -> &'a str {
    sec.get(key)
        .and_then(|v| v.trim_matches('"').split('"').next())
        .unwrap_or_else(|| panic!("missing key {key}"))
}

fn u32_value(sec: &BTreeMap<String, String>, key: &str) -> u32 {
    let raw = sec.get(key).unwrap_or_else(|| panic!("missing key {key}"));
    parse_u32(raw)
}

fn parse_u32(raw: &str) -> u32 {
    let s = raw.replace('_', "");
    if let Some(hex) = s.strip_prefix("0x") {
        u32::from_str_radix(hex, 16).unwrap()
    } else {
        s.parse().unwrap()
    }
}

fn parse_pin(pin: &str) -> (u8, u8) {
    let bytes = pin.as_bytes();
    assert!(bytes.len() >= 3 && bytes[0] == b'P');
    let port = match bytes[1] as char {
        'A' => 0,
        'B' => 1,
        'C' => 2,
        'D' => 3,
        'E' => 4,
        'H' => 5,
        _ => panic!("unknown port in {pin}"),
    };
    let pin_num: u8 = pin[2..].parse().unwrap();
    (port, pin_num)
}

fn pin_pcr(kind: &str) -> u16 {
    match kind {
        "alternate_push_pull" => 0x0100,
        "spi_alt" => 0x0000,
        "alternate_pullup" => 0x0140,
        "i2c_alternate" => 0x0167,
        "output_high" => 0x0123,
        _ => panic!("unknown PCR kind {kind}"),
    }
}

fn i2s_pcr(pin: &str) -> u16 {
    match pin {
        "PB13" => 0x0100,
        _ => 0x0000,
    }
}

fn usart_baud_regs(pclk1: u32, baudrate: u32) -> (u8, u32) {
    let target = baudrate as u64;
    let mut best_err = u64::MAX;
    let mut best_psc = 0u8;
    let mut best_di = 0u8;
    let mut best_df = 0u8;

    for psc_reg in 0u32..=3 {
        let psc = 1u32 << (2 * psc_reg);
        let uclk = (pclk1 / psc) as u64;
        if uclk < target * 16 {
            break;
        }
        let lo_raw = (uclk + 16 * target - 1) / (16 * target);
        let hi_raw = (255 * uclk) / (2048 * target);
        let lo = lo_raw.max(1).min(256);
        let hi = hi_raw.max(1).min(256);
        if lo > hi {
            continue;
        }
        for di_p1 in lo..=hi {
            let num = 2048u64 * di_p1 * target;
            let q = (num + uclk / 2) / uclk;
            if !(128..=255).contains(&q) {
                continue;
            }
            let den = 2048u64 * di_p1;
            let actual = (uclk * q + den / 2) / den;
            let err = actual.abs_diff(target);
            if err < best_err {
                best_err = err;
                best_psc = psc_reg as u8;
                best_di = (di_p1 - 1) as u8;
                best_df = (q - 128) as u8;
            }
        }
    }

    // BRR reset value leaves bit 7 set. The PAC field writer only covers
    // DIV_FRACTION[6:0] and DIV_INTEGER[15:8], so the current runtime path
    // preserves bit 7 when it writes BRR.
    (best_psc as u8, (best_di as u32) << 8 | 0x80 | best_df as u32)
}

fn i2c_ccr(pclk3: u32, target_freq: u32) -> u32 {
    for presc in 0u32..8 {
        let divsum = if presc == 0 { 3 } else { 2 };
        let i2c_clk = pclk3 / (1u32 << presc);
        let period = i2c_clk / target_freq;
        let overhead = 2 * divsum + 5;
        if period <= overhead {
            continue;
        }
        let scl_high = period - overhead;
        if scl_high > 31 * 2 {
            continue;
        }
        let shighw = scl_high / 2;
        let sloww = scl_high - shighw;
        return sloww | (shighw << 8) | (presc << 16);
    }
    panic!("cannot represent I2C frequency {target_freq}");
}

fn spi_mbr(pclk1: u32, target_freq: u32) -> u8 {
    for mbr in 0u8..8 {
        let div = 2u32 << mbr;
        if pclk1 / div <= target_freq {
            return mbr;
        }
    }
    7
}

fn spi_mode_bits(mode: u32) -> u32 {
    match mode {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        _ => panic!("invalid SPI mode {mode}"),
    }
}

fn i2s_clk_div(freq_in: u32, bit_clk_freq: u32) -> (u8, bool) {
    let target = bit_clk_freq * 8;
    let mut divider = freq_in / target;
    assert!(divider >= 2, "I2S divider below minimum");
    let odd = (divider & 1) != 0;
    if odd {
        divider -= 1;
    }
    let i2sdiv = divider / 2;
    assert!(i2sdiv <= 0xFF, "I2S divider above maximum");
    (i2sdiv as u8, odd)
}

fn i2s_cfgr(sec: &BTreeMap<String, String>) -> u32 {
    let std = match string_value(sec, "standard") {
        "philips" => 0,
        "msb" => 1,
        "lsb" => 2,
        "pcm" => 3,
        v => panic!("invalid I2S standard {v}"),
    };
    let datlen = match u32_value(sec, "data_length") {
        16 => 0,
        24 => 1,
        32 => 2,
        v => panic!("invalid I2S data_length {v}"),
    };
    let chlen = match u32_value(sec, "channel_length") {
        16 => 0,
        32 => 1,
        v => panic!("invalid I2S channel_length {v}"),
    };
    std | (datlen << 2) | (chlen << 4)
}

fn dma_global_ch(name: &str) -> u8 {
    match name {
        "DMA1_CH0" => 0,
        "DMA1_CH1" => 1,
        "DMA1_CH2" => 2,
        "DMA1_CH3" => 3,
        "DMA2_CH0" => 4,
        "DMA2_CH1" => 5,
        "DMA2_CH2" => 6,
        "DMA2_CH3" => 7,
        _ => panic!("unknown DMA channel {name}"),
    }
}

fn usart_af(usart: &str, pin: &str, tx: bool) -> u8 {
    match (usart, pin, tx) {
        ("USART1", "PA9", true) => 32,
        ("USART1", "PA10", false) => 33,
        ("USART2", "PA2", true) => 36,
        ("USART2", "PA3", false) => 37,
        ("USART4", "PB3", true) => 36,
        ("USART4", "PB4", false) => 37,
        _ => panic!("illegal USART pin {usart} {pin}"),
    }
}

fn spi_af(spi: &str, pin: &str, signal: &str) -> u8 {
    match (spi, pin, signal) {
        ("SPI1", "PA5", "sck") => 43,
        ("SPI1", "PA6", "miso") => 41,
        ("SPI1", "PA7", "mosi") => 40,
        _ => panic!("illegal SPI pin {spi} {pin} {signal}"),
    }
}

fn i2c_af(i2c: &str, pin: &str, signal: &str) -> u8 {
    match (i2c, pin, signal) {
        ("I2C1", "PC0", "scl") => 49,
        ("I2C1", "PC1", "sda") => 48,
        ("I2C3", "PB8", "scl") => 49,
        ("I2C3", "PB9", "sda") => 48,
        _ => panic!("illegal I2C pin {i2c} {pin} {signal}"),
    }
}

fn i2s_af(i2s: &str, pin: &str, signal: &str) -> u8 {
    match (i2s, pin, signal) {
        ("I2S3", "PB12", "mclk") => 10,
        ("I2S3", "PB13", "ck") => 55,
        ("I2S3", "PB14", "ws") => 54,
        ("I2S3", "PB15", "sd") => 52,
        _ => panic!("illegal I2S pin {i2s} {pin} {signal}"),
    }
}
