#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x0c],
    pwr_stpmcr: PwrStpmcr,
    _reserved1: [u8; 0x02],
    cmu_pericksel: CmuPericksel,
    cmu_i2scksel: CmuI2scksel,
    pwr_rampc0: PwrRampc0,
    pwr_ramopm: PwrRamopm,
    _reserved5: [u8; 0x02],
    mpu_ippr: MpuIppr,
    cmu_scfgr: CmuScfgr,
    cmu_ufsckcfgr: CmuUfsckcfgr,
    _reserved8: [u8; 0x01],
    cmu_ckswr: CmuCkswr,
    _reserved9: [u8; 0x03],
    cmu_pllcr: CmuPllcr,
    _reserved10: [u8; 0x03],
    cmu_upllcr: CmuUpllcr,
    _reserved11: [u8; 0x03],
    cmu_xtalcr: CmuXtalcr,
    _reserved12: [u8; 0x03],
    cmu_hrccr: CmuHrccr,
    _reserved13: [u8; 0x01],
    cmu_mrccr: CmuMrccr,
    _reserved14: [u8; 0x03],
    cmu_oscstbsr: CmuOscstbsr,
    cmu_mco1cfgr: CmuMco1cfgr,
    cmu_mco2cfgr: CmuMco2cfgr,
    cmu_tpiuckcfgr: CmuTpiuckcfgr,
    cmu_xtalstdcr: CmuXtalstdcr,
    cmu_xtalstdsr: CmuXtalstdsr,
    _reserved20: [u8; 0x1f],
    cmu_mrctrm: CmuMrctrm,
    cmu_hrctrm: CmuHrctrm,
    _reserved22: [u8; 0x3f],
    cmu_xtalstbcr: CmuXtalstbcr,
    _reserved23: [u8; 0x1d],
    rmu_rstf0: RmuRstf0,
    _reserved24: [u8; 0x1e],
    pwr_pvdicr: PwrPvdicr,
    pwr_pvddsr: PwrPvddsr,
    _reserved26: [u8; 0x1e],
    cmu_pllcfgr: CmuPllcfgr,
    cmu_upllcfgr: CmuUpllcfgr,
    _reserved28: [u8; 0x02f6],
    pwr_fprc: PwrFprc,
    pwr_pwrc0: PwrPwrc0,
    pwr_pwrc1: PwrPwrc1,
    pwr_pwrc2: PwrPwrc2,
    pwr_pwrc3: PwrPwrc3,
    pwr_pdwke0: PwrPdwke0,
    pwr_pdwke1: PwrPdwke1,
    pwr_pdwke2: PwrPdwke2,
    pwr_pdwkes: PwrPdwkes,
    pwr_pdwkf0: PwrPdwkf0,
    pwr_pdwkf1: PwrPdwkf1,
    pwr_pwcmr: PwrPwcmr,
    _reserved40: [u8; 0x04],
    pwr_mdswcr: PwrMdswcr,
    cmu_xtalcfgr: CmuXtalcfgr,
    _reserved42: [u8; 0x01],
    pwr_pvdcr0: PwrPvdcr0,
    pwr_pvdcr1: PwrPvdcr1,
    pwr_pvdfcr: PwrPvdfcr,
    pwr_pvdlcr: PwrPvdlcr,
    _reserved46: [u8; 0x0a],
    cmu_xtal32cr: CmuXtal32cr,
    cmu_xtal32cfgr: CmuXtal32cfgr,
    _reserved48: [u8; 0x03],
    cmu_xtal32nfr: CmuXtal32nfr,
    _reserved49: [u8; 0x01],
    cmu_lrccr: CmuLrccr,
    _reserved50: [u8; 0x01],
    cmu_lrctrm: CmuLrctrm,
    _reserved51: [u8; 0x01],
    pwr_xtal32cs: PwrXtal32cs,
}
impl RegisterBlock {
    #[doc = "0x0c - desc PWR_STPMCR"]
    #[inline(always)]
    pub const fn pwr_stpmcr(&self) -> &PwrStpmcr {
        &self.pwr_stpmcr
    }
    #[doc = "0x10 - desc CMU_PERICKSEL"]
    #[inline(always)]
    pub const fn cmu_pericksel(&self) -> &CmuPericksel {
        &self.cmu_pericksel
    }
    #[doc = "0x12 - desc CMU_I2SCKSEL"]
    #[inline(always)]
    pub const fn cmu_i2scksel(&self) -> &CmuI2scksel {
        &self.cmu_i2scksel
    }
    #[doc = "0x14 - desc PWR_RAMPC0"]
    #[inline(always)]
    pub const fn pwr_rampc0(&self) -> &PwrRampc0 {
        &self.pwr_rampc0
    }
    #[doc = "0x18 - desc PWR_RAMOPM"]
    #[inline(always)]
    pub const fn pwr_ramopm(&self) -> &PwrRamopm {
        &self.pwr_ramopm
    }
    #[doc = "0x1c - desc MPU_IPPR"]
    #[inline(always)]
    pub const fn mpu_ippr(&self) -> &MpuIppr {
        &self.mpu_ippr
    }
    #[doc = "0x20 - desc CMU_SCFGR"]
    #[inline(always)]
    pub const fn cmu_scfgr(&self) -> &CmuScfgr {
        &self.cmu_scfgr
    }
    #[doc = "0x24 - desc CMU_UFSCKCFGR"]
    #[inline(always)]
    pub const fn cmu_ufsckcfgr(&self) -> &CmuUfsckcfgr {
        &self.cmu_ufsckcfgr
    }
    #[doc = "0x26 - desc CMU_CKSWR"]
    #[inline(always)]
    pub const fn cmu_ckswr(&self) -> &CmuCkswr {
        &self.cmu_ckswr
    }
    #[doc = "0x2a - desc CMU_PLLCR"]
    #[inline(always)]
    pub const fn cmu_pllcr(&self) -> &CmuPllcr {
        &self.cmu_pllcr
    }
    #[doc = "0x2e - desc CMU_UPLLCR"]
    #[inline(always)]
    pub const fn cmu_upllcr(&self) -> &CmuUpllcr {
        &self.cmu_upllcr
    }
    #[doc = "0x32 - desc CMU_XTALCR"]
    #[inline(always)]
    pub const fn cmu_xtalcr(&self) -> &CmuXtalcr {
        &self.cmu_xtalcr
    }
    #[doc = "0x36 - desc CMU_HRCCR"]
    #[inline(always)]
    pub const fn cmu_hrccr(&self) -> &CmuHrccr {
        &self.cmu_hrccr
    }
    #[doc = "0x38 - desc CMU_MRCCR"]
    #[inline(always)]
    pub const fn cmu_mrccr(&self) -> &CmuMrccr {
        &self.cmu_mrccr
    }
    #[doc = "0x3c - desc CMU_OSCSTBSR"]
    #[inline(always)]
    pub const fn cmu_oscstbsr(&self) -> &CmuOscstbsr {
        &self.cmu_oscstbsr
    }
    #[doc = "0x3d - desc CMU_MCO1CFGR"]
    #[inline(always)]
    pub const fn cmu_mco1cfgr(&self) -> &CmuMco1cfgr {
        &self.cmu_mco1cfgr
    }
    #[doc = "0x3e - desc CMU_MCO2CFGR"]
    #[inline(always)]
    pub const fn cmu_mco2cfgr(&self) -> &CmuMco2cfgr {
        &self.cmu_mco2cfgr
    }
    #[doc = "0x3f - desc CMU_TPIUCKCFGR"]
    #[inline(always)]
    pub const fn cmu_tpiuckcfgr(&self) -> &CmuTpiuckcfgr {
        &self.cmu_tpiuckcfgr
    }
    #[doc = "0x40 - desc CMU_XTALSTDCR"]
    #[inline(always)]
    pub const fn cmu_xtalstdcr(&self) -> &CmuXtalstdcr {
        &self.cmu_xtalstdcr
    }
    #[doc = "0x41 - desc CMU_XTALSTDSR"]
    #[inline(always)]
    pub const fn cmu_xtalstdsr(&self) -> &CmuXtalstdsr {
        &self.cmu_xtalstdsr
    }
    #[doc = "0x61 - desc CMU_MRCTRM"]
    #[inline(always)]
    pub const fn cmu_mrctrm(&self) -> &CmuMrctrm {
        &self.cmu_mrctrm
    }
    #[doc = "0x62 - desc CMU_HRCTRM"]
    #[inline(always)]
    pub const fn cmu_hrctrm(&self) -> &CmuHrctrm {
        &self.cmu_hrctrm
    }
    #[doc = "0xa2 - desc CMU_XTALSTBCR"]
    #[inline(always)]
    pub const fn cmu_xtalstbcr(&self) -> &CmuXtalstbcr {
        &self.cmu_xtalstbcr
    }
    #[doc = "0xc0 - desc RMU_RSTF0"]
    #[inline(always)]
    pub const fn rmu_rstf0(&self) -> &RmuRstf0 {
        &self.rmu_rstf0
    }
    #[doc = "0xe0 - desc PWR_PVDICR"]
    #[inline(always)]
    pub const fn pwr_pvdicr(&self) -> &PwrPvdicr {
        &self.pwr_pvdicr
    }
    #[doc = "0xe1 - desc PWR_PVDDSR"]
    #[inline(always)]
    pub const fn pwr_pvddsr(&self) -> &PwrPvddsr {
        &self.pwr_pvddsr
    }
    #[doc = "0x100 - desc CMU_PLLCFGR"]
    #[inline(always)]
    pub const fn cmu_pllcfgr(&self) -> &CmuPllcfgr {
        &self.cmu_pllcfgr
    }
    #[doc = "0x104 - desc CMU_UPLLCFGR"]
    #[inline(always)]
    pub const fn cmu_upllcfgr(&self) -> &CmuUpllcfgr {
        &self.cmu_upllcfgr
    }
    #[doc = "0x3fe - desc PWR_FPRC"]
    #[inline(always)]
    pub const fn pwr_fprc(&self) -> &PwrFprc {
        &self.pwr_fprc
    }
    #[doc = "0x400 - desc PWR_PWRC0"]
    #[inline(always)]
    pub const fn pwr_pwrc0(&self) -> &PwrPwrc0 {
        &self.pwr_pwrc0
    }
    #[doc = "0x401 - desc PWR_PWRC1"]
    #[inline(always)]
    pub const fn pwr_pwrc1(&self) -> &PwrPwrc1 {
        &self.pwr_pwrc1
    }
    #[doc = "0x402 - desc PWR_PWRC2"]
    #[inline(always)]
    pub const fn pwr_pwrc2(&self) -> &PwrPwrc2 {
        &self.pwr_pwrc2
    }
    #[doc = "0x403 - desc PWR_PWRC3"]
    #[inline(always)]
    pub const fn pwr_pwrc3(&self) -> &PwrPwrc3 {
        &self.pwr_pwrc3
    }
    #[doc = "0x404 - desc PWR_PDWKE0"]
    #[inline(always)]
    pub const fn pwr_pdwke0(&self) -> &PwrPdwke0 {
        &self.pwr_pdwke0
    }
    #[doc = "0x405 - desc PWR_PDWKE1"]
    #[inline(always)]
    pub const fn pwr_pdwke1(&self) -> &PwrPdwke1 {
        &self.pwr_pdwke1
    }
    #[doc = "0x406 - desc PWR_PDWKE2"]
    #[inline(always)]
    pub const fn pwr_pdwke2(&self) -> &PwrPdwke2 {
        &self.pwr_pdwke2
    }
    #[doc = "0x407 - desc PWR_PDWKES"]
    #[inline(always)]
    pub const fn pwr_pdwkes(&self) -> &PwrPdwkes {
        &self.pwr_pdwkes
    }
    #[doc = "0x408 - desc PWR_PDWKF0"]
    #[inline(always)]
    pub const fn pwr_pdwkf0(&self) -> &PwrPdwkf0 {
        &self.pwr_pdwkf0
    }
    #[doc = "0x409 - desc PWR_PDWKF1"]
    #[inline(always)]
    pub const fn pwr_pdwkf1(&self) -> &PwrPdwkf1 {
        &self.pwr_pdwkf1
    }
    #[doc = "0x40a - desc PWR_PWCMR"]
    #[inline(always)]
    pub const fn pwr_pwcmr(&self) -> &PwrPwcmr {
        &self.pwr_pwcmr
    }
    #[doc = "0x40f - desc PWR_MDSWCR"]
    #[inline(always)]
    pub const fn pwr_mdswcr(&self) -> &PwrMdswcr {
        &self.pwr_mdswcr
    }
    #[doc = "0x410 - desc CMU_XTALCFGR"]
    #[inline(always)]
    pub const fn cmu_xtalcfgr(&self) -> &CmuXtalcfgr {
        &self.cmu_xtalcfgr
    }
    #[doc = "0x412 - desc PWR_PVDCR0"]
    #[inline(always)]
    pub const fn pwr_pvdcr0(&self) -> &PwrPvdcr0 {
        &self.pwr_pvdcr0
    }
    #[doc = "0x413 - desc PWR_PVDCR1"]
    #[inline(always)]
    pub const fn pwr_pvdcr1(&self) -> &PwrPvdcr1 {
        &self.pwr_pvdcr1
    }
    #[doc = "0x414 - desc PWR_PVDFCR"]
    #[inline(always)]
    pub const fn pwr_pvdfcr(&self) -> &PwrPvdfcr {
        &self.pwr_pvdfcr
    }
    #[doc = "0x415 - desc PWR_PVDLCR"]
    #[inline(always)]
    pub const fn pwr_pvdlcr(&self) -> &PwrPvdlcr {
        &self.pwr_pvdlcr
    }
    #[doc = "0x420 - desc CMU_XTAL32CR"]
    #[inline(always)]
    pub const fn cmu_xtal32cr(&self) -> &CmuXtal32cr {
        &self.cmu_xtal32cr
    }
    #[doc = "0x421 - desc CMU_XTAL32CFGR"]
    #[inline(always)]
    pub const fn cmu_xtal32cfgr(&self) -> &CmuXtal32cfgr {
        &self.cmu_xtal32cfgr
    }
    #[doc = "0x425 - desc CMU_XTAL32NFR"]
    #[inline(always)]
    pub const fn cmu_xtal32nfr(&self) -> &CmuXtal32nfr {
        &self.cmu_xtal32nfr
    }
    #[doc = "0x427 - desc CMU_LRCCR"]
    #[inline(always)]
    pub const fn cmu_lrccr(&self) -> &CmuLrccr {
        &self.cmu_lrccr
    }
    #[doc = "0x429 - desc CMU_LRCTRM"]
    #[inline(always)]
    pub const fn cmu_lrctrm(&self) -> &CmuLrctrm {
        &self.cmu_lrctrm
    }
    #[doc = "0x42b - desc PWR_XTAL32CS"]
    #[inline(always)]
    pub const fn pwr_xtal32cs(&self) -> &PwrXtal32cs {
        &self.pwr_xtal32cs
    }
}
#[doc = "PWR_STPMCR (rw) register accessor: desc PWR_STPMCR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_stpmcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_stpmcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_stpmcr`] module"]
#[doc(alias = "PWR_STPMCR")]
pub type PwrStpmcr = crate::Reg<pwr_stpmcr::PwrStpmcrSpec>;
#[doc = "desc PWR_STPMCR"]
pub mod pwr_stpmcr;
#[doc = "CMU_PERICKSEL (rw) register accessor: desc CMU_PERICKSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_pericksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_pericksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_pericksel`] module"]
#[doc(alias = "CMU_PERICKSEL")]
pub type CmuPericksel = crate::Reg<cmu_pericksel::CmuPerickselSpec>;
#[doc = "desc CMU_PERICKSEL"]
pub mod cmu_pericksel;
#[doc = "CMU_I2SCKSEL (rw) register accessor: desc CMU_I2SCKSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_i2scksel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_i2scksel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_i2scksel`] module"]
#[doc(alias = "CMU_I2SCKSEL")]
pub type CmuI2scksel = crate::Reg<cmu_i2scksel::CmuI2sckselSpec>;
#[doc = "desc CMU_I2SCKSEL"]
pub mod cmu_i2scksel;
#[doc = "PWR_RAMPC0 (rw) register accessor: desc PWR_RAMPC0\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_rampc0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_rampc0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_rampc0`] module"]
#[doc(alias = "PWR_RAMPC0")]
pub type PwrRampc0 = crate::Reg<pwr_rampc0::PwrRampc0Spec>;
#[doc = "desc PWR_RAMPC0"]
pub mod pwr_rampc0;
#[doc = "PWR_RAMOPM (rw) register accessor: desc PWR_RAMOPM\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_ramopm::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_ramopm::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_ramopm`] module"]
#[doc(alias = "PWR_RAMOPM")]
pub type PwrRamopm = crate::Reg<pwr_ramopm::PwrRamopmSpec>;
#[doc = "desc PWR_RAMOPM"]
pub mod pwr_ramopm;
#[doc = "MPU_IPPR (rw) register accessor: desc MPU_IPPR\n\nYou can [`read`](crate::Reg::read) this register and get [`mpu_ippr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mpu_ippr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mpu_ippr`] module"]
#[doc(alias = "MPU_IPPR")]
pub type MpuIppr = crate::Reg<mpu_ippr::MpuIpprSpec>;
#[doc = "desc MPU_IPPR"]
pub mod mpu_ippr;
#[doc = "CMU_SCFGR (rw) register accessor: desc CMU_SCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_scfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_scfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_scfgr`] module"]
#[doc(alias = "CMU_SCFGR")]
pub type CmuScfgr = crate::Reg<cmu_scfgr::CmuScfgrSpec>;
#[doc = "desc CMU_SCFGR"]
pub mod cmu_scfgr;
#[doc = "CMU_UFSCKCFGR (rw) register accessor: desc CMU_UFSCKCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_ufsckcfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_ufsckcfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_ufsckcfgr`] module"]
#[doc(alias = "CMU_UFSCKCFGR")]
pub type CmuUfsckcfgr = crate::Reg<cmu_ufsckcfgr::CmuUfsckcfgrSpec>;
#[doc = "desc CMU_UFSCKCFGR"]
pub mod cmu_ufsckcfgr;
#[doc = "CMU_CKSWR (rw) register accessor: desc CMU_CKSWR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_ckswr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_ckswr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_ckswr`] module"]
#[doc(alias = "CMU_CKSWR")]
pub type CmuCkswr = crate::Reg<cmu_ckswr::CmuCkswrSpec>;
#[doc = "desc CMU_CKSWR"]
pub mod cmu_ckswr;
#[doc = "CMU_PLLCR (rw) register accessor: desc CMU_PLLCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_pllcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_pllcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_pllcr`] module"]
#[doc(alias = "CMU_PLLCR")]
pub type CmuPllcr = crate::Reg<cmu_pllcr::CmuPllcrSpec>;
#[doc = "desc CMU_PLLCR"]
pub mod cmu_pllcr;
#[doc = "CMU_UPLLCR (rw) register accessor: desc CMU_UPLLCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_upllcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_upllcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_upllcr`] module"]
#[doc(alias = "CMU_UPLLCR")]
pub type CmuUpllcr = crate::Reg<cmu_upllcr::CmuUpllcrSpec>;
#[doc = "desc CMU_UPLLCR"]
pub mod cmu_upllcr;
#[doc = "CMU_XTALCR (rw) register accessor: desc CMU_XTALCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtalcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtalcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtalcr`] module"]
#[doc(alias = "CMU_XTALCR")]
pub type CmuXtalcr = crate::Reg<cmu_xtalcr::CmuXtalcrSpec>;
#[doc = "desc CMU_XTALCR"]
pub mod cmu_xtalcr;
#[doc = "CMU_HRCCR (rw) register accessor: desc CMU_HRCCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_hrccr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_hrccr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_hrccr`] module"]
#[doc(alias = "CMU_HRCCR")]
pub type CmuHrccr = crate::Reg<cmu_hrccr::CmuHrccrSpec>;
#[doc = "desc CMU_HRCCR"]
pub mod cmu_hrccr;
#[doc = "CMU_MRCCR (rw) register accessor: desc CMU_MRCCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mrccr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mrccr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_mrccr`] module"]
#[doc(alias = "CMU_MRCCR")]
pub type CmuMrccr = crate::Reg<cmu_mrccr::CmuMrccrSpec>;
#[doc = "desc CMU_MRCCR"]
pub mod cmu_mrccr;
#[doc = "CMU_OSCSTBSR (rw) register accessor: desc CMU_OSCSTBSR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_oscstbsr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_oscstbsr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_oscstbsr`] module"]
#[doc(alias = "CMU_OSCSTBSR")]
pub type CmuOscstbsr = crate::Reg<cmu_oscstbsr::CmuOscstbsrSpec>;
#[doc = "desc CMU_OSCSTBSR"]
pub mod cmu_oscstbsr;
#[doc = "CMU_MCO1CFGR (rw) register accessor: desc CMU_MCO1CFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mco1cfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mco1cfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_mco1cfgr`] module"]
#[doc(alias = "CMU_MCO1CFGR")]
pub type CmuMco1cfgr = crate::Reg<cmu_mco1cfgr::CmuMco1cfgrSpec>;
#[doc = "desc CMU_MCO1CFGR"]
pub mod cmu_mco1cfgr;
#[doc = "CMU_MCO2CFGR (rw) register accessor: desc CMU_MCO2CFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mco2cfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mco2cfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_mco2cfgr`] module"]
#[doc(alias = "CMU_MCO2CFGR")]
pub type CmuMco2cfgr = crate::Reg<cmu_mco2cfgr::CmuMco2cfgrSpec>;
#[doc = "desc CMU_MCO2CFGR"]
pub mod cmu_mco2cfgr;
#[doc = "CMU_TPIUCKCFGR (rw) register accessor: desc CMU_TPIUCKCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_tpiuckcfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_tpiuckcfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_tpiuckcfgr`] module"]
#[doc(alias = "CMU_TPIUCKCFGR")]
pub type CmuTpiuckcfgr = crate::Reg<cmu_tpiuckcfgr::CmuTpiuckcfgrSpec>;
#[doc = "desc CMU_TPIUCKCFGR"]
pub mod cmu_tpiuckcfgr;
#[doc = "CMU_XTALSTDCR (rw) register accessor: desc CMU_XTALSTDCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtalstdcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtalstdcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtalstdcr`] module"]
#[doc(alias = "CMU_XTALSTDCR")]
pub type CmuXtalstdcr = crate::Reg<cmu_xtalstdcr::CmuXtalstdcrSpec>;
#[doc = "desc CMU_XTALSTDCR"]
pub mod cmu_xtalstdcr;
#[doc = "CMU_XTALSTDSR (rw) register accessor: desc CMU_XTALSTDSR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtalstdsr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtalstdsr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtalstdsr`] module"]
#[doc(alias = "CMU_XTALSTDSR")]
pub type CmuXtalstdsr = crate::Reg<cmu_xtalstdsr::CmuXtalstdsrSpec>;
#[doc = "desc CMU_XTALSTDSR"]
pub mod cmu_xtalstdsr;
#[doc = "CMU_MRCTRM (rw) register accessor: desc CMU_MRCTRM\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mrctrm::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mrctrm::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_mrctrm`] module"]
#[doc(alias = "CMU_MRCTRM")]
pub type CmuMrctrm = crate::Reg<cmu_mrctrm::CmuMrctrmSpec>;
#[doc = "desc CMU_MRCTRM"]
pub mod cmu_mrctrm;
#[doc = "CMU_HRCTRM (rw) register accessor: desc CMU_HRCTRM\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_hrctrm::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_hrctrm::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_hrctrm`] module"]
#[doc(alias = "CMU_HRCTRM")]
pub type CmuHrctrm = crate::Reg<cmu_hrctrm::CmuHrctrmSpec>;
#[doc = "desc CMU_HRCTRM"]
pub mod cmu_hrctrm;
#[doc = "CMU_XTALSTBCR (rw) register accessor: desc CMU_XTALSTBCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtalstbcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtalstbcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtalstbcr`] module"]
#[doc(alias = "CMU_XTALSTBCR")]
pub type CmuXtalstbcr = crate::Reg<cmu_xtalstbcr::CmuXtalstbcrSpec>;
#[doc = "desc CMU_XTALSTBCR"]
pub mod cmu_xtalstbcr;
#[doc = "RMU_RSTF0 (rw) register accessor: desc RMU_RSTF0\n\nYou can [`read`](crate::Reg::read) this register and get [`rmu_rstf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rmu_rstf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rmu_rstf0`] module"]
#[doc(alias = "RMU_RSTF0")]
pub type RmuRstf0 = crate::Reg<rmu_rstf0::RmuRstf0Spec>;
#[doc = "desc RMU_RSTF0"]
pub mod rmu_rstf0;
#[doc = "PWR_PVDICR (rw) register accessor: desc PWR_PVDICR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pvdicr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pvdicr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pvdicr`] module"]
#[doc(alias = "PWR_PVDICR")]
pub type PwrPvdicr = crate::Reg<pwr_pvdicr::PwrPvdicrSpec>;
#[doc = "desc PWR_PVDICR"]
pub mod pwr_pvdicr;
#[doc = "PWR_PVDDSR (rw) register accessor: desc PWR_PVDDSR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pvddsr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pvddsr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pvddsr`] module"]
#[doc(alias = "PWR_PVDDSR")]
pub type PwrPvddsr = crate::Reg<pwr_pvddsr::PwrPvddsrSpec>;
#[doc = "desc PWR_PVDDSR"]
pub mod pwr_pvddsr;
#[doc = "CMU_PLLCFGR (rw) register accessor: desc CMU_PLLCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_pllcfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_pllcfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_pllcfgr`] module"]
#[doc(alias = "CMU_PLLCFGR")]
pub type CmuPllcfgr = crate::Reg<cmu_pllcfgr::CmuPllcfgrSpec>;
#[doc = "desc CMU_PLLCFGR"]
pub mod cmu_pllcfgr;
#[doc = "CMU_UPLLCFGR (rw) register accessor: desc CMU_UPLLCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_upllcfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_upllcfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_upllcfgr`] module"]
#[doc(alias = "CMU_UPLLCFGR")]
pub type CmuUpllcfgr = crate::Reg<cmu_upllcfgr::CmuUpllcfgrSpec>;
#[doc = "desc CMU_UPLLCFGR"]
pub mod cmu_upllcfgr;
#[doc = "PWR_FPRC (rw) register accessor: desc PWR_FPRC\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_fprc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_fprc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_fprc`] module"]
#[doc(alias = "PWR_FPRC")]
pub type PwrFprc = crate::Reg<pwr_fprc::PwrFprcSpec>;
#[doc = "desc PWR_FPRC"]
pub mod pwr_fprc;
#[doc = "PWR_PWRC0 (rw) register accessor: desc PWR_PWRC0\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pwrc0`] module"]
#[doc(alias = "PWR_PWRC0")]
pub type PwrPwrc0 = crate::Reg<pwr_pwrc0::PwrPwrc0Spec>;
#[doc = "desc PWR_PWRC0"]
pub mod pwr_pwrc0;
#[doc = "PWR_PWRC1 (rw) register accessor: desc PWR_PWRC1\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pwrc1`] module"]
#[doc(alias = "PWR_PWRC1")]
pub type PwrPwrc1 = crate::Reg<pwr_pwrc1::PwrPwrc1Spec>;
#[doc = "desc PWR_PWRC1"]
pub mod pwr_pwrc1;
#[doc = "PWR_PWRC2 (rw) register accessor: desc PWR_PWRC2\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pwrc2`] module"]
#[doc(alias = "PWR_PWRC2")]
pub type PwrPwrc2 = crate::Reg<pwr_pwrc2::PwrPwrc2Spec>;
#[doc = "desc PWR_PWRC2"]
pub mod pwr_pwrc2;
#[doc = "PWR_PWRC3 (rw) register accessor: desc PWR_PWRC3\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pwrc3`] module"]
#[doc(alias = "PWR_PWRC3")]
pub type PwrPwrc3 = crate::Reg<pwr_pwrc3::PwrPwrc3Spec>;
#[doc = "desc PWR_PWRC3"]
pub mod pwr_pwrc3;
#[doc = "PWR_PDWKE0 (rw) register accessor: desc PWR_PDWKE0\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pdwke0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pdwke0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pdwke0`] module"]
#[doc(alias = "PWR_PDWKE0")]
pub type PwrPdwke0 = crate::Reg<pwr_pdwke0::PwrPdwke0Spec>;
#[doc = "desc PWR_PDWKE0"]
pub mod pwr_pdwke0;
#[doc = "PWR_PDWKE1 (rw) register accessor: desc PWR_PDWKE1\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pdwke1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pdwke1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pdwke1`] module"]
#[doc(alias = "PWR_PDWKE1")]
pub type PwrPdwke1 = crate::Reg<pwr_pdwke1::PwrPdwke1Spec>;
#[doc = "desc PWR_PDWKE1"]
pub mod pwr_pdwke1;
#[doc = "PWR_PDWKE2 (rw) register accessor: desc PWR_PDWKE2\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pdwke2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pdwke2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pdwke2`] module"]
#[doc(alias = "PWR_PDWKE2")]
pub type PwrPdwke2 = crate::Reg<pwr_pdwke2::PwrPdwke2Spec>;
#[doc = "desc PWR_PDWKE2"]
pub mod pwr_pdwke2;
#[doc = "PWR_PDWKES (rw) register accessor: desc PWR_PDWKES\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pdwkes::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pdwkes::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pdwkes`] module"]
#[doc(alias = "PWR_PDWKES")]
pub type PwrPdwkes = crate::Reg<pwr_pdwkes::PwrPdwkesSpec>;
#[doc = "desc PWR_PDWKES"]
pub mod pwr_pdwkes;
#[doc = "PWR_PDWKF0 (rw) register accessor: desc PWR_PDWKF0\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pdwkf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pdwkf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pdwkf0`] module"]
#[doc(alias = "PWR_PDWKF0")]
pub type PwrPdwkf0 = crate::Reg<pwr_pdwkf0::PwrPdwkf0Spec>;
#[doc = "desc PWR_PDWKF0"]
pub mod pwr_pdwkf0;
#[doc = "PWR_PDWKF1 (rw) register accessor: desc PWR_PDWKF1\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pdwkf1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pdwkf1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pdwkf1`] module"]
#[doc(alias = "PWR_PDWKF1")]
pub type PwrPdwkf1 = crate::Reg<pwr_pdwkf1::PwrPdwkf1Spec>;
#[doc = "desc PWR_PDWKF1"]
pub mod pwr_pdwkf1;
#[doc = "PWR_PWCMR (rw) register accessor: desc PWR_PWCMR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwcmr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwcmr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pwcmr`] module"]
#[doc(alias = "PWR_PWCMR")]
pub type PwrPwcmr = crate::Reg<pwr_pwcmr::PwrPwcmrSpec>;
#[doc = "desc PWR_PWCMR"]
pub mod pwr_pwcmr;
#[doc = "PWR_MDSWCR (rw) register accessor: desc PWR_MDSWCR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_mdswcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_mdswcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_mdswcr`] module"]
#[doc(alias = "PWR_MDSWCR")]
pub type PwrMdswcr = crate::Reg<pwr_mdswcr::PwrMdswcrSpec>;
#[doc = "desc PWR_MDSWCR"]
pub mod pwr_mdswcr;
#[doc = "CMU_XTALCFGR (rw) register accessor: desc CMU_XTALCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtalcfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtalcfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtalcfgr`] module"]
#[doc(alias = "CMU_XTALCFGR")]
pub type CmuXtalcfgr = crate::Reg<cmu_xtalcfgr::CmuXtalcfgrSpec>;
#[doc = "desc CMU_XTALCFGR"]
pub mod cmu_xtalcfgr;
#[doc = "PWR_PVDCR0 (rw) register accessor: desc PWR_PVDCR0\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pvdcr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pvdcr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pvdcr0`] module"]
#[doc(alias = "PWR_PVDCR0")]
pub type PwrPvdcr0 = crate::Reg<pwr_pvdcr0::PwrPvdcr0Spec>;
#[doc = "desc PWR_PVDCR0"]
pub mod pwr_pvdcr0;
#[doc = "PWR_PVDCR1 (rw) register accessor: desc PWR_PVDCR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pvdcr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pvdcr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pvdcr1`] module"]
#[doc(alias = "PWR_PVDCR1")]
pub type PwrPvdcr1 = crate::Reg<pwr_pvdcr1::PwrPvdcr1Spec>;
#[doc = "desc PWR_PVDCR1"]
pub mod pwr_pvdcr1;
#[doc = "PWR_PVDFCR (rw) register accessor: desc PWR_PVDFCR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pvdfcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pvdfcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pvdfcr`] module"]
#[doc(alias = "PWR_PVDFCR")]
pub type PwrPvdfcr = crate::Reg<pwr_pvdfcr::PwrPvdfcrSpec>;
#[doc = "desc PWR_PVDFCR"]
pub mod pwr_pvdfcr;
#[doc = "PWR_PVDLCR (rw) register accessor: desc PWR_PVDLCR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pvdlcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pvdlcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_pvdlcr`] module"]
#[doc(alias = "PWR_PVDLCR")]
pub type PwrPvdlcr = crate::Reg<pwr_pvdlcr::PwrPvdlcrSpec>;
#[doc = "desc PWR_PVDLCR"]
pub mod pwr_pvdlcr;
#[doc = "CMU_XTAL32CR (rw) register accessor: desc CMU_XTAL32CR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtal32cr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtal32cr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtal32cr`] module"]
#[doc(alias = "CMU_XTAL32CR")]
pub type CmuXtal32cr = crate::Reg<cmu_xtal32cr::CmuXtal32crSpec>;
#[doc = "desc CMU_XTAL32CR"]
pub mod cmu_xtal32cr;
#[doc = "CMU_XTAL32CFGR (rw) register accessor: desc CMU_XTAL32CFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtal32cfgr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtal32cfgr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtal32cfgr`] module"]
#[doc(alias = "CMU_XTAL32CFGR")]
pub type CmuXtal32cfgr = crate::Reg<cmu_xtal32cfgr::CmuXtal32cfgrSpec>;
#[doc = "desc CMU_XTAL32CFGR"]
pub mod cmu_xtal32cfgr;
#[doc = "CMU_XTAL32NFR (rw) register accessor: desc CMU_XTAL32NFR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtal32nfr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtal32nfr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_xtal32nfr`] module"]
#[doc(alias = "CMU_XTAL32NFR")]
pub type CmuXtal32nfr = crate::Reg<cmu_xtal32nfr::CmuXtal32nfrSpec>;
#[doc = "desc CMU_XTAL32NFR"]
pub mod cmu_xtal32nfr;
#[doc = "CMU_LRCCR (rw) register accessor: desc CMU_LRCCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_lrccr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_lrccr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_lrccr`] module"]
#[doc(alias = "CMU_LRCCR")]
pub type CmuLrccr = crate::Reg<cmu_lrccr::CmuLrccrSpec>;
#[doc = "desc CMU_LRCCR"]
pub mod cmu_lrccr;
#[doc = "CMU_LRCTRM (rw) register accessor: desc CMU_LRCTRM\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_lrctrm::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_lrctrm::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmu_lrctrm`] module"]
#[doc(alias = "CMU_LRCTRM")]
pub type CmuLrctrm = crate::Reg<cmu_lrctrm::CmuLrctrmSpec>;
#[doc = "desc CMU_LRCTRM"]
pub mod cmu_lrctrm;
#[doc = "PWR_XTAL32CS (rw) register accessor: desc PWR_XTAL32CS\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_xtal32cs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_xtal32cs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_xtal32cs`] module"]
#[doc(alias = "PWR_XTAL32CS")]
pub type PwrXtal32cs = crate::Reg<pwr_xtal32cs::PwrXtal32csSpec>;
#[doc = "desc PWR_XTAL32CS"]
pub mod pwr_xtal32cs;
