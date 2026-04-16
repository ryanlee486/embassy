#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    int_sfttrg: IntSfttrg,
    dcu1_trgsel: Dcu1Trgsel,
    dcu2_trgsel: Dcu2Trgsel,
    dcu3_trgsel: Dcu3Trgsel,
    dcu4_trgsel: Dcu4Trgsel,
    dma1_trgsel0: Dma1Trgsel0,
    dma1_trgsel1: Dma1Trgsel1,
    dma1_trgsel2: Dma1Trgsel2,
    dma1_trgsel3: Dma1Trgsel3,
    dma2_trgsel0: Dma2Trgsel0,
    dma2_trgsel1: Dma2Trgsel1,
    dma2_trgsel2: Dma2Trgsel2,
    dma2_trgsel3: Dma2Trgsel3,
    dma_trgselrc: DmaTrgselrc,
    tmr6_htssr0: Tmr6Htssr0,
    tmr6_htssr1: Tmr6Htssr1,
    tmr0_htssr: Tmr0Htssr,
    pevnttrgsr12: Pevnttrgsr12,
    pevnttrgsr34: Pevnttrgsr34,
    tmra_htssr0: TmraHtssr0,
    tmra_htssr1: TmraHtssr1,
    ots_trg: OtsTrg,
    adc1_itrgselr0: Adc1Itrgselr0,
    adc1_itrgselr1: Adc1Itrgselr1,
    adc2_itrgselr0: Adc2Itrgselr0,
    adc2_itrgselr1: Adc2Itrgselr1,
    comtrg1: Comtrg1,
    comtrg2: Comtrg2,
    _reserved28: [u8; 0x90],
    pevntdirr1: Pevntdirr1,
    pevntidr1: Pevntidr1,
    pevntodr1: Pevntodr1,
    pevntorr1: Pevntorr1,
    pevntosr1: Pevntosr1,
    pevntrisr1: Pevntrisr1,
    pevntfal1: Pevntfal1,
    pevntdirr2: Pevntdirr2,
    pevntidr2: Pevntidr2,
    pevntodr2: Pevntodr2,
    pevntorr2: Pevntorr2,
    pevntosr2: Pevntosr2,
    pevntrisr2: Pevntrisr2,
    pevntfal2: Pevntfal2,
    pevntdirr3: Pevntdirr3,
    pevntidr3: Pevntidr3,
    pevntodr3: Pevntodr3,
    pevntorr3: Pevntorr3,
    pevntosr3: Pevntosr3,
    pevntrisr3: Pevntrisr3,
    pevntfal3: Pevntfal3,
    pevntdirr4: Pevntdirr4,
    pevntidr4: Pevntidr4,
    pevntodr4: Pevntodr4,
    pevntorr4: Pevntorr4,
    pevntosr4: Pevntosr4,
    pevntrisr4: Pevntrisr4,
    pevntfal4: Pevntfal4,
    pevntnfcr: Pevntnfcr,
}
impl RegisterBlock {
    #[doc = "0x00 - desc INT_SFTTRG"]
    #[inline(always)]
    pub const fn int_sfttrg(&self) -> &IntSfttrg {
        &self.int_sfttrg
    }
    #[doc = "0x04 - desc DCU1_TRGSEL"]
    #[inline(always)]
    pub const fn dcu1_trgsel(&self) -> &Dcu1Trgsel {
        &self.dcu1_trgsel
    }
    #[doc = "0x08 - desc DCU2_TRGSEL"]
    #[inline(always)]
    pub const fn dcu2_trgsel(&self) -> &Dcu2Trgsel {
        &self.dcu2_trgsel
    }
    #[doc = "0x0c - desc DCU3_TRGSEL"]
    #[inline(always)]
    pub const fn dcu3_trgsel(&self) -> &Dcu3Trgsel {
        &self.dcu3_trgsel
    }
    #[doc = "0x10 - desc DCU4_TRGSEL"]
    #[inline(always)]
    pub const fn dcu4_trgsel(&self) -> &Dcu4Trgsel {
        &self.dcu4_trgsel
    }
    #[doc = "0x14 - desc DMA1_TRGSEL0"]
    #[inline(always)]
    pub const fn dma1_trgsel0(&self) -> &Dma1Trgsel0 {
        &self.dma1_trgsel0
    }
    #[doc = "0x18 - desc DMA1_TRGSEL1"]
    #[inline(always)]
    pub const fn dma1_trgsel1(&self) -> &Dma1Trgsel1 {
        &self.dma1_trgsel1
    }
    #[doc = "0x1c - desc DMA1_TRGSEL2"]
    #[inline(always)]
    pub const fn dma1_trgsel2(&self) -> &Dma1Trgsel2 {
        &self.dma1_trgsel2
    }
    #[doc = "0x20 - desc DMA1_TRGSEL3"]
    #[inline(always)]
    pub const fn dma1_trgsel3(&self) -> &Dma1Trgsel3 {
        &self.dma1_trgsel3
    }
    #[doc = "0x24 - desc DMA2_TRGSEL0"]
    #[inline(always)]
    pub const fn dma2_trgsel0(&self) -> &Dma2Trgsel0 {
        &self.dma2_trgsel0
    }
    #[doc = "0x28 - desc DMA2_TRGSEL1"]
    #[inline(always)]
    pub const fn dma2_trgsel1(&self) -> &Dma2Trgsel1 {
        &self.dma2_trgsel1
    }
    #[doc = "0x2c - desc DMA2_TRGSEL2"]
    #[inline(always)]
    pub const fn dma2_trgsel2(&self) -> &Dma2Trgsel2 {
        &self.dma2_trgsel2
    }
    #[doc = "0x30 - desc DMA2_TRGSEL3"]
    #[inline(always)]
    pub const fn dma2_trgsel3(&self) -> &Dma2Trgsel3 {
        &self.dma2_trgsel3
    }
    #[doc = "0x34 - desc DMA_TRGSELRC"]
    #[inline(always)]
    pub const fn dma_trgselrc(&self) -> &DmaTrgselrc {
        &self.dma_trgselrc
    }
    #[doc = "0x38 - desc TMR6_HTSSR0"]
    #[inline(always)]
    pub const fn tmr6_htssr0(&self) -> &Tmr6Htssr0 {
        &self.tmr6_htssr0
    }
    #[doc = "0x3c - desc TMR6_HTSSR1"]
    #[inline(always)]
    pub const fn tmr6_htssr1(&self) -> &Tmr6Htssr1 {
        &self.tmr6_htssr1
    }
    #[doc = "0x40 - desc TMR0_HTSSR"]
    #[inline(always)]
    pub const fn tmr0_htssr(&self) -> &Tmr0Htssr {
        &self.tmr0_htssr
    }
    #[doc = "0x44 - desc PEVNTTRGSR12"]
    #[inline(always)]
    pub const fn pevnttrgsr12(&self) -> &Pevnttrgsr12 {
        &self.pevnttrgsr12
    }
    #[doc = "0x48 - desc PEVNTTRGSR34"]
    #[inline(always)]
    pub const fn pevnttrgsr34(&self) -> &Pevnttrgsr34 {
        &self.pevnttrgsr34
    }
    #[doc = "0x4c - desc TMRA_HTSSR0"]
    #[inline(always)]
    pub const fn tmra_htssr0(&self) -> &TmraHtssr0 {
        &self.tmra_htssr0
    }
    #[doc = "0x50 - desc TMRA_HTSSR1"]
    #[inline(always)]
    pub const fn tmra_htssr1(&self) -> &TmraHtssr1 {
        &self.tmra_htssr1
    }
    #[doc = "0x54 - desc OTS_TRG"]
    #[inline(always)]
    pub const fn ots_trg(&self) -> &OtsTrg {
        &self.ots_trg
    }
    #[doc = "0x58 - desc ADC1_ITRGSELR0"]
    #[inline(always)]
    pub const fn adc1_itrgselr0(&self) -> &Adc1Itrgselr0 {
        &self.adc1_itrgselr0
    }
    #[doc = "0x5c - desc ADC1_ITRGSELR1"]
    #[inline(always)]
    pub const fn adc1_itrgselr1(&self) -> &Adc1Itrgselr1 {
        &self.adc1_itrgselr1
    }
    #[doc = "0x60 - desc ADC2_ITRGSELR0"]
    #[inline(always)]
    pub const fn adc2_itrgselr0(&self) -> &Adc2Itrgselr0 {
        &self.adc2_itrgselr0
    }
    #[doc = "0x64 - desc ADC2_ITRGSELR1"]
    #[inline(always)]
    pub const fn adc2_itrgselr1(&self) -> &Adc2Itrgselr1 {
        &self.adc2_itrgselr1
    }
    #[doc = "0x68 - desc COMTRG1"]
    #[inline(always)]
    pub const fn comtrg1(&self) -> &Comtrg1 {
        &self.comtrg1
    }
    #[doc = "0x6c - desc COMTRG2"]
    #[inline(always)]
    pub const fn comtrg2(&self) -> &Comtrg2 {
        &self.comtrg2
    }
    #[doc = "0x100 - desc PEVNTDIRR1"]
    #[inline(always)]
    pub const fn pevntdirr1(&self) -> &Pevntdirr1 {
        &self.pevntdirr1
    }
    #[doc = "0x104 - desc PEVNTIDR1"]
    #[inline(always)]
    pub const fn pevntidr1(&self) -> &Pevntidr1 {
        &self.pevntidr1
    }
    #[doc = "0x108 - desc PEVNTODR1"]
    #[inline(always)]
    pub const fn pevntodr1(&self) -> &Pevntodr1 {
        &self.pevntodr1
    }
    #[doc = "0x10c - desc PEVNTORR1"]
    #[inline(always)]
    pub const fn pevntorr1(&self) -> &Pevntorr1 {
        &self.pevntorr1
    }
    #[doc = "0x110 - desc PEVNTOSR1"]
    #[inline(always)]
    pub const fn pevntosr1(&self) -> &Pevntosr1 {
        &self.pevntosr1
    }
    #[doc = "0x114 - desc PEVNTRISR1"]
    #[inline(always)]
    pub const fn pevntrisr1(&self) -> &Pevntrisr1 {
        &self.pevntrisr1
    }
    #[doc = "0x118 - desc PEVNTFAL1"]
    #[inline(always)]
    pub const fn pevntfal1(&self) -> &Pevntfal1 {
        &self.pevntfal1
    }
    #[doc = "0x11c - desc PEVNTDIRR2"]
    #[inline(always)]
    pub const fn pevntdirr2(&self) -> &Pevntdirr2 {
        &self.pevntdirr2
    }
    #[doc = "0x120 - desc PEVNTIDR2"]
    #[inline(always)]
    pub const fn pevntidr2(&self) -> &Pevntidr2 {
        &self.pevntidr2
    }
    #[doc = "0x124 - desc PEVNTODR2"]
    #[inline(always)]
    pub const fn pevntodr2(&self) -> &Pevntodr2 {
        &self.pevntodr2
    }
    #[doc = "0x128 - desc PEVNTORR2"]
    #[inline(always)]
    pub const fn pevntorr2(&self) -> &Pevntorr2 {
        &self.pevntorr2
    }
    #[doc = "0x12c - desc PEVNTOSR2"]
    #[inline(always)]
    pub const fn pevntosr2(&self) -> &Pevntosr2 {
        &self.pevntosr2
    }
    #[doc = "0x130 - desc PEVNTRISR2"]
    #[inline(always)]
    pub const fn pevntrisr2(&self) -> &Pevntrisr2 {
        &self.pevntrisr2
    }
    #[doc = "0x134 - desc PEVNTFAL2"]
    #[inline(always)]
    pub const fn pevntfal2(&self) -> &Pevntfal2 {
        &self.pevntfal2
    }
    #[doc = "0x138 - desc PEVNTDIRR3"]
    #[inline(always)]
    pub const fn pevntdirr3(&self) -> &Pevntdirr3 {
        &self.pevntdirr3
    }
    #[doc = "0x13c - desc PEVNTIDR3"]
    #[inline(always)]
    pub const fn pevntidr3(&self) -> &Pevntidr3 {
        &self.pevntidr3
    }
    #[doc = "0x140 - desc PEVNTODR3"]
    #[inline(always)]
    pub const fn pevntodr3(&self) -> &Pevntodr3 {
        &self.pevntodr3
    }
    #[doc = "0x144 - desc PEVNTORR3"]
    #[inline(always)]
    pub const fn pevntorr3(&self) -> &Pevntorr3 {
        &self.pevntorr3
    }
    #[doc = "0x148 - desc PEVNTOSR3"]
    #[inline(always)]
    pub const fn pevntosr3(&self) -> &Pevntosr3 {
        &self.pevntosr3
    }
    #[doc = "0x14c - desc PEVNTRISR3"]
    #[inline(always)]
    pub const fn pevntrisr3(&self) -> &Pevntrisr3 {
        &self.pevntrisr3
    }
    #[doc = "0x150 - desc PEVNTFAL3"]
    #[inline(always)]
    pub const fn pevntfal3(&self) -> &Pevntfal3 {
        &self.pevntfal3
    }
    #[doc = "0x154 - desc PEVNTDIRR4"]
    #[inline(always)]
    pub const fn pevntdirr4(&self) -> &Pevntdirr4 {
        &self.pevntdirr4
    }
    #[doc = "0x158 - desc PEVNTIDR4"]
    #[inline(always)]
    pub const fn pevntidr4(&self) -> &Pevntidr4 {
        &self.pevntidr4
    }
    #[doc = "0x15c - desc PEVNTODR4"]
    #[inline(always)]
    pub const fn pevntodr4(&self) -> &Pevntodr4 {
        &self.pevntodr4
    }
    #[doc = "0x160 - desc PEVNTORR4"]
    #[inline(always)]
    pub const fn pevntorr4(&self) -> &Pevntorr4 {
        &self.pevntorr4
    }
    #[doc = "0x164 - desc PEVNTOSR4"]
    #[inline(always)]
    pub const fn pevntosr4(&self) -> &Pevntosr4 {
        &self.pevntosr4
    }
    #[doc = "0x168 - desc PEVNTRISR4"]
    #[inline(always)]
    pub const fn pevntrisr4(&self) -> &Pevntrisr4 {
        &self.pevntrisr4
    }
    #[doc = "0x16c - desc PEVNTFAL4"]
    #[inline(always)]
    pub const fn pevntfal4(&self) -> &Pevntfal4 {
        &self.pevntfal4
    }
    #[doc = "0x170 - desc PEVNTNFCR"]
    #[inline(always)]
    pub const fn pevntnfcr(&self) -> &Pevntnfcr {
        &self.pevntnfcr
    }
}
#[doc = "INT_SFTTRG (w) register accessor: desc INT_SFTTRG\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_sfttrg::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_sfttrg`] module"]
#[doc(alias = "INT_SFTTRG")]
pub type IntSfttrg = crate::Reg<int_sfttrg::IntSfttrgSpec>;
#[doc = "desc INT_SFTTRG"]
pub mod int_sfttrg;
#[doc = "DCU1_TRGSEL (rw) register accessor: desc DCU1_TRGSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`dcu1_trgsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcu1_trgsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcu1_trgsel`] module"]
#[doc(alias = "DCU1_TRGSEL")]
pub type Dcu1Trgsel = crate::Reg<dcu1_trgsel::Dcu1TrgselSpec>;
#[doc = "desc DCU1_TRGSEL"]
pub mod dcu1_trgsel;
#[doc = "DCU2_TRGSEL (rw) register accessor: desc DCU2_TRGSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`dcu2_trgsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcu2_trgsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcu2_trgsel`] module"]
#[doc(alias = "DCU2_TRGSEL")]
pub type Dcu2Trgsel = crate::Reg<dcu2_trgsel::Dcu2TrgselSpec>;
#[doc = "desc DCU2_TRGSEL"]
pub mod dcu2_trgsel;
#[doc = "DCU3_TRGSEL (rw) register accessor: desc DCU3_TRGSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`dcu3_trgsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcu3_trgsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcu3_trgsel`] module"]
#[doc(alias = "DCU3_TRGSEL")]
pub type Dcu3Trgsel = crate::Reg<dcu3_trgsel::Dcu3TrgselSpec>;
#[doc = "desc DCU3_TRGSEL"]
pub mod dcu3_trgsel;
#[doc = "DCU4_TRGSEL (rw) register accessor: desc DCU4_TRGSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`dcu4_trgsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcu4_trgsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcu4_trgsel`] module"]
#[doc(alias = "DCU4_TRGSEL")]
pub type Dcu4Trgsel = crate::Reg<dcu4_trgsel::Dcu4TrgselSpec>;
#[doc = "desc DCU4_TRGSEL"]
pub mod dcu4_trgsel;
#[doc = "DMA1_TRGSEL0 (rw) register accessor: desc DMA1_TRGSEL0\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_trgsel0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_trgsel0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_trgsel0`] module"]
#[doc(alias = "DMA1_TRGSEL0")]
pub type Dma1Trgsel0 = crate::Reg<dma1_trgsel0::Dma1Trgsel0Spec>;
#[doc = "desc DMA1_TRGSEL0"]
pub mod dma1_trgsel0;
#[doc = "DMA1_TRGSEL1 (rw) register accessor: desc DMA1_TRGSEL1\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_trgsel1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_trgsel1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_trgsel1`] module"]
#[doc(alias = "DMA1_TRGSEL1")]
pub type Dma1Trgsel1 = crate::Reg<dma1_trgsel1::Dma1Trgsel1Spec>;
#[doc = "desc DMA1_TRGSEL1"]
pub mod dma1_trgsel1;
#[doc = "DMA1_TRGSEL2 (rw) register accessor: desc DMA1_TRGSEL2\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_trgsel2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_trgsel2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_trgsel2`] module"]
#[doc(alias = "DMA1_TRGSEL2")]
pub type Dma1Trgsel2 = crate::Reg<dma1_trgsel2::Dma1Trgsel2Spec>;
#[doc = "desc DMA1_TRGSEL2"]
pub mod dma1_trgsel2;
#[doc = "DMA1_TRGSEL3 (rw) register accessor: desc DMA1_TRGSEL3\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_trgsel3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_trgsel3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_trgsel3`] module"]
#[doc(alias = "DMA1_TRGSEL3")]
pub type Dma1Trgsel3 = crate::Reg<dma1_trgsel3::Dma1Trgsel3Spec>;
#[doc = "desc DMA1_TRGSEL3"]
pub mod dma1_trgsel3;
#[doc = "DMA2_TRGSEL0 (rw) register accessor: desc DMA2_TRGSEL0\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_trgsel0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_trgsel0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_trgsel0`] module"]
#[doc(alias = "DMA2_TRGSEL0")]
pub type Dma2Trgsel0 = crate::Reg<dma2_trgsel0::Dma2Trgsel0Spec>;
#[doc = "desc DMA2_TRGSEL0"]
pub mod dma2_trgsel0;
#[doc = "DMA2_TRGSEL1 (rw) register accessor: desc DMA2_TRGSEL1\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_trgsel1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_trgsel1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_trgsel1`] module"]
#[doc(alias = "DMA2_TRGSEL1")]
pub type Dma2Trgsel1 = crate::Reg<dma2_trgsel1::Dma2Trgsel1Spec>;
#[doc = "desc DMA2_TRGSEL1"]
pub mod dma2_trgsel1;
#[doc = "DMA2_TRGSEL2 (rw) register accessor: desc DMA2_TRGSEL2\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_trgsel2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_trgsel2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_trgsel2`] module"]
#[doc(alias = "DMA2_TRGSEL2")]
pub type Dma2Trgsel2 = crate::Reg<dma2_trgsel2::Dma2Trgsel2Spec>;
#[doc = "desc DMA2_TRGSEL2"]
pub mod dma2_trgsel2;
#[doc = "DMA2_TRGSEL3 (rw) register accessor: desc DMA2_TRGSEL3\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_trgsel3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_trgsel3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_trgsel3`] module"]
#[doc(alias = "DMA2_TRGSEL3")]
pub type Dma2Trgsel3 = crate::Reg<dma2_trgsel3::Dma2Trgsel3Spec>;
#[doc = "desc DMA2_TRGSEL3"]
pub mod dma2_trgsel3;
#[doc = "DMA_TRGSELRC (rw) register accessor: desc DMA_TRGSELRC\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_trgselrc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_trgselrc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_trgselrc`] module"]
#[doc(alias = "DMA_TRGSELRC")]
pub type DmaTrgselrc = crate::Reg<dma_trgselrc::DmaTrgselrcSpec>;
#[doc = "desc DMA_TRGSELRC"]
pub mod dma_trgselrc;
#[doc = "TMR6_HTSSR0 (rw) register accessor: desc TMR6_HTSSR0\n\nYou can [`read`](crate::Reg::read) this register and get [`tmr6_htssr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tmr6_htssr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmr6_htssr0`] module"]
#[doc(alias = "TMR6_HTSSR0")]
pub type Tmr6Htssr0 = crate::Reg<tmr6_htssr0::Tmr6Htssr0Spec>;
#[doc = "desc TMR6_HTSSR0"]
pub mod tmr6_htssr0;
#[doc = "TMR6_HTSSR1 (rw) register accessor: desc TMR6_HTSSR1\n\nYou can [`read`](crate::Reg::read) this register and get [`tmr6_htssr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tmr6_htssr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmr6_htssr1`] module"]
#[doc(alias = "TMR6_HTSSR1")]
pub type Tmr6Htssr1 = crate::Reg<tmr6_htssr1::Tmr6Htssr1Spec>;
#[doc = "desc TMR6_HTSSR1"]
pub mod tmr6_htssr1;
#[doc = "TMR0_HTSSR (rw) register accessor: desc TMR0_HTSSR\n\nYou can [`read`](crate::Reg::read) this register and get [`tmr0_htssr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tmr0_htssr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmr0_htssr`] module"]
#[doc(alias = "TMR0_HTSSR")]
pub type Tmr0Htssr = crate::Reg<tmr0_htssr::Tmr0HtssrSpec>;
#[doc = "desc TMR0_HTSSR"]
pub mod tmr0_htssr;
#[doc = "PEVNTTRGSR12 (rw) register accessor: desc PEVNTTRGSR12\n\nYou can [`read`](crate::Reg::read) this register and get [`pevnttrgsr12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevnttrgsr12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevnttrgsr12`] module"]
#[doc(alias = "PEVNTTRGSR12")]
pub type Pevnttrgsr12 = crate::Reg<pevnttrgsr12::Pevnttrgsr12Spec>;
#[doc = "desc PEVNTTRGSR12"]
pub mod pevnttrgsr12;
#[doc = "PEVNTTRGSR34 (rw) register accessor: desc PEVNTTRGSR34\n\nYou can [`read`](crate::Reg::read) this register and get [`pevnttrgsr34::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevnttrgsr34::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevnttrgsr34`] module"]
#[doc(alias = "PEVNTTRGSR34")]
pub type Pevnttrgsr34 = crate::Reg<pevnttrgsr34::Pevnttrgsr34Spec>;
#[doc = "desc PEVNTTRGSR34"]
pub mod pevnttrgsr34;
#[doc = "TMRA_HTSSR0 (rw) register accessor: desc TMRA_HTSSR0\n\nYou can [`read`](crate::Reg::read) this register and get [`tmra_htssr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tmra_htssr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmra_htssr0`] module"]
#[doc(alias = "TMRA_HTSSR0")]
pub type TmraHtssr0 = crate::Reg<tmra_htssr0::TmraHtssr0Spec>;
#[doc = "desc TMRA_HTSSR0"]
pub mod tmra_htssr0;
#[doc = "TMRA_HTSSR1 (rw) register accessor: desc TMRA_HTSSR1\n\nYou can [`read`](crate::Reg::read) this register and get [`tmra_htssr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tmra_htssr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmra_htssr1`] module"]
#[doc(alias = "TMRA_HTSSR1")]
pub type TmraHtssr1 = crate::Reg<tmra_htssr1::TmraHtssr1Spec>;
#[doc = "desc TMRA_HTSSR1"]
pub mod tmra_htssr1;
#[doc = "OTS_TRG (rw) register accessor: desc OTS_TRG\n\nYou can [`read`](crate::Reg::read) this register and get [`ots_trg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ots_trg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ots_trg`] module"]
#[doc(alias = "OTS_TRG")]
pub type OtsTrg = crate::Reg<ots_trg::OtsTrgSpec>;
#[doc = "desc OTS_TRG"]
pub mod ots_trg;
#[doc = "ADC1_ITRGSELR0 (rw) register accessor: desc ADC1_ITRGSELR0\n\nYou can [`read`](crate::Reg::read) this register and get [`adc1_itrgselr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adc1_itrgselr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adc1_itrgselr0`] module"]
#[doc(alias = "ADC1_ITRGSELR0")]
pub type Adc1Itrgselr0 = crate::Reg<adc1_itrgselr0::Adc1Itrgselr0Spec>;
#[doc = "desc ADC1_ITRGSELR0"]
pub mod adc1_itrgselr0;
#[doc = "ADC1_ITRGSELR1 (rw) register accessor: desc ADC1_ITRGSELR1\n\nYou can [`read`](crate::Reg::read) this register and get [`adc1_itrgselr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adc1_itrgselr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adc1_itrgselr1`] module"]
#[doc(alias = "ADC1_ITRGSELR1")]
pub type Adc1Itrgselr1 = crate::Reg<adc1_itrgselr1::Adc1Itrgselr1Spec>;
#[doc = "desc ADC1_ITRGSELR1"]
pub mod adc1_itrgselr1;
#[doc = "ADC2_ITRGSELR0 (rw) register accessor: desc ADC2_ITRGSELR0\n\nYou can [`read`](crate::Reg::read) this register and get [`adc2_itrgselr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adc2_itrgselr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adc2_itrgselr0`] module"]
#[doc(alias = "ADC2_ITRGSELR0")]
pub type Adc2Itrgselr0 = crate::Reg<adc2_itrgselr0::Adc2Itrgselr0Spec>;
#[doc = "desc ADC2_ITRGSELR0"]
pub mod adc2_itrgselr0;
#[doc = "ADC2_ITRGSELR1 (rw) register accessor: desc ADC2_ITRGSELR1\n\nYou can [`read`](crate::Reg::read) this register and get [`adc2_itrgselr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adc2_itrgselr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@adc2_itrgselr1`] module"]
#[doc(alias = "ADC2_ITRGSELR1")]
pub type Adc2Itrgselr1 = crate::Reg<adc2_itrgselr1::Adc2Itrgselr1Spec>;
#[doc = "desc ADC2_ITRGSELR1"]
pub mod adc2_itrgselr1;
#[doc = "COMTRG1 (rw) register accessor: desc COMTRG1\n\nYou can [`read`](crate::Reg::read) this register and get [`comtrg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comtrg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comtrg1`] module"]
#[doc(alias = "COMTRG1")]
pub type Comtrg1 = crate::Reg<comtrg1::Comtrg1Spec>;
#[doc = "desc COMTRG1"]
pub mod comtrg1;
#[doc = "COMTRG2 (rw) register accessor: desc COMTRG2\n\nYou can [`read`](crate::Reg::read) this register and get [`comtrg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comtrg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comtrg2`] module"]
#[doc(alias = "COMTRG2")]
pub type Comtrg2 = crate::Reg<comtrg2::Comtrg2Spec>;
#[doc = "desc COMTRG2"]
pub mod comtrg2;
#[doc = "PEVNTDIRR1 (rw) register accessor: desc PEVNTDIRR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntdirr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntdirr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntdirr1`] module"]
#[doc(alias = "PEVNTDIRR1")]
pub type Pevntdirr1 = crate::Reg<pevntdirr1::Pevntdirr1Spec>;
#[doc = "desc PEVNTDIRR1"]
pub mod pevntdirr1;
#[doc = "PEVNTIDR1 (r) register accessor: desc PEVNTIDR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntidr1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntidr1`] module"]
#[doc(alias = "PEVNTIDR1")]
pub type Pevntidr1 = crate::Reg<pevntidr1::Pevntidr1Spec>;
#[doc = "desc PEVNTIDR1"]
pub mod pevntidr1;
#[doc = "PEVNTODR1 (rw) register accessor: desc PEVNTODR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntodr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntodr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntodr1`] module"]
#[doc(alias = "PEVNTODR1")]
pub type Pevntodr1 = crate::Reg<pevntodr1::Pevntodr1Spec>;
#[doc = "desc PEVNTODR1"]
pub mod pevntodr1;
#[doc = "PEVNTORR1 (rw) register accessor: desc PEVNTORR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntorr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntorr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntorr1`] module"]
#[doc(alias = "PEVNTORR1")]
pub type Pevntorr1 = crate::Reg<pevntorr1::Pevntorr1Spec>;
#[doc = "desc PEVNTORR1"]
pub mod pevntorr1;
#[doc = "PEVNTOSR1 (rw) register accessor: desc PEVNTOSR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntosr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntosr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntosr1`] module"]
#[doc(alias = "PEVNTOSR1")]
pub type Pevntosr1 = crate::Reg<pevntosr1::Pevntosr1Spec>;
#[doc = "desc PEVNTOSR1"]
pub mod pevntosr1;
#[doc = "PEVNTRISR1 (rw) register accessor: desc PEVNTRISR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntrisr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntrisr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntrisr1`] module"]
#[doc(alias = "PEVNTRISR1")]
pub type Pevntrisr1 = crate::Reg<pevntrisr1::Pevntrisr1Spec>;
#[doc = "desc PEVNTRISR1"]
pub mod pevntrisr1;
#[doc = "PEVNTFAL1 (rw) register accessor: desc PEVNTFAL1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntfal1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntfal1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntfal1`] module"]
#[doc(alias = "PEVNTFAL1")]
pub type Pevntfal1 = crate::Reg<pevntfal1::Pevntfal1Spec>;
#[doc = "desc PEVNTFAL1"]
pub mod pevntfal1;
#[doc = "PEVNTDIRR2 (rw) register accessor: desc PEVNTDIRR2\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntdirr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntdirr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntdirr2`] module"]
#[doc(alias = "PEVNTDIRR2")]
pub type Pevntdirr2 = crate::Reg<pevntdirr2::Pevntdirr2Spec>;
#[doc = "desc PEVNTDIRR2"]
pub mod pevntdirr2;
#[doc = "PEVNTIDR2 (r) register accessor: desc PEVNTIDR2\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntidr2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntidr2`] module"]
#[doc(alias = "PEVNTIDR2")]
pub type Pevntidr2 = crate::Reg<pevntidr2::Pevntidr2Spec>;
#[doc = "desc PEVNTIDR2"]
pub mod pevntidr2;
#[doc = "PEVNTODR2 (rw) register accessor: desc PEVNTODR2\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntodr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntodr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntodr2`] module"]
#[doc(alias = "PEVNTODR2")]
pub type Pevntodr2 = crate::Reg<pevntodr2::Pevntodr2Spec>;
#[doc = "desc PEVNTODR2"]
pub mod pevntodr2;
#[doc = "PEVNTORR2 (rw) register accessor: desc PEVNTORR2\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntorr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntorr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntorr2`] module"]
#[doc(alias = "PEVNTORR2")]
pub type Pevntorr2 = crate::Reg<pevntorr2::Pevntorr2Spec>;
#[doc = "desc PEVNTORR2"]
pub mod pevntorr2;
#[doc = "PEVNTOSR2 (rw) register accessor: desc PEVNTOSR2\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntosr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntosr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntosr2`] module"]
#[doc(alias = "PEVNTOSR2")]
pub type Pevntosr2 = crate::Reg<pevntosr2::Pevntosr2Spec>;
#[doc = "desc PEVNTOSR2"]
pub mod pevntosr2;
#[doc = "PEVNTRISR2 (rw) register accessor: desc PEVNTRISR2\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntrisr2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntrisr2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntrisr2`] module"]
#[doc(alias = "PEVNTRISR2")]
pub type Pevntrisr2 = crate::Reg<pevntrisr2::Pevntrisr2Spec>;
#[doc = "desc PEVNTRISR2"]
pub mod pevntrisr2;
#[doc = "PEVNTFAL2 (rw) register accessor: desc PEVNTFAL2\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntfal2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntfal2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntfal2`] module"]
#[doc(alias = "PEVNTFAL2")]
pub type Pevntfal2 = crate::Reg<pevntfal2::Pevntfal2Spec>;
#[doc = "desc PEVNTFAL2"]
pub mod pevntfal2;
#[doc = "PEVNTDIRR3 (rw) register accessor: desc PEVNTDIRR3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntdirr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntdirr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntdirr3`] module"]
#[doc(alias = "PEVNTDIRR3")]
pub type Pevntdirr3 = crate::Reg<pevntdirr3::Pevntdirr3Spec>;
#[doc = "desc PEVNTDIRR3"]
pub mod pevntdirr3;
#[doc = "PEVNTIDR3 (r) register accessor: desc PEVNTIDR3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntidr3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntidr3`] module"]
#[doc(alias = "PEVNTIDR3")]
pub type Pevntidr3 = crate::Reg<pevntidr3::Pevntidr3Spec>;
#[doc = "desc PEVNTIDR3"]
pub mod pevntidr3;
#[doc = "PEVNTODR3 (rw) register accessor: desc PEVNTODR3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntodr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntodr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntodr3`] module"]
#[doc(alias = "PEVNTODR3")]
pub type Pevntodr3 = crate::Reg<pevntodr3::Pevntodr3Spec>;
#[doc = "desc PEVNTODR3"]
pub mod pevntodr3;
#[doc = "PEVNTORR3 (rw) register accessor: desc PEVNTORR3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntorr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntorr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntorr3`] module"]
#[doc(alias = "PEVNTORR3")]
pub type Pevntorr3 = crate::Reg<pevntorr3::Pevntorr3Spec>;
#[doc = "desc PEVNTORR3"]
pub mod pevntorr3;
#[doc = "PEVNTOSR3 (rw) register accessor: desc PEVNTOSR3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntosr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntosr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntosr3`] module"]
#[doc(alias = "PEVNTOSR3")]
pub type Pevntosr3 = crate::Reg<pevntosr3::Pevntosr3Spec>;
#[doc = "desc PEVNTOSR3"]
pub mod pevntosr3;
#[doc = "PEVNTRISR3 (rw) register accessor: desc PEVNTRISR3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntrisr3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntrisr3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntrisr3`] module"]
#[doc(alias = "PEVNTRISR3")]
pub type Pevntrisr3 = crate::Reg<pevntrisr3::Pevntrisr3Spec>;
#[doc = "desc PEVNTRISR3"]
pub mod pevntrisr3;
#[doc = "PEVNTFAL3 (rw) register accessor: desc PEVNTFAL3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntfal3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntfal3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntfal3`] module"]
#[doc(alias = "PEVNTFAL3")]
pub type Pevntfal3 = crate::Reg<pevntfal3::Pevntfal3Spec>;
#[doc = "desc PEVNTFAL3"]
pub mod pevntfal3;
#[doc = "PEVNTDIRR4 (rw) register accessor: desc PEVNTDIRR4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntdirr4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntdirr4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntdirr4`] module"]
#[doc(alias = "PEVNTDIRR4")]
pub type Pevntdirr4 = crate::Reg<pevntdirr4::Pevntdirr4Spec>;
#[doc = "desc PEVNTDIRR4"]
pub mod pevntdirr4;
#[doc = "PEVNTIDR4 (r) register accessor: desc PEVNTIDR4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntidr4::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntidr4`] module"]
#[doc(alias = "PEVNTIDR4")]
pub type Pevntidr4 = crate::Reg<pevntidr4::Pevntidr4Spec>;
#[doc = "desc PEVNTIDR4"]
pub mod pevntidr4;
#[doc = "PEVNTODR4 (rw) register accessor: desc PEVNTODR4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntodr4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntodr4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntodr4`] module"]
#[doc(alias = "PEVNTODR4")]
pub type Pevntodr4 = crate::Reg<pevntodr4::Pevntodr4Spec>;
#[doc = "desc PEVNTODR4"]
pub mod pevntodr4;
#[doc = "PEVNTORR4 (rw) register accessor: desc PEVNTORR4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntorr4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntorr4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntorr4`] module"]
#[doc(alias = "PEVNTORR4")]
pub type Pevntorr4 = crate::Reg<pevntorr4::Pevntorr4Spec>;
#[doc = "desc PEVNTORR4"]
pub mod pevntorr4;
#[doc = "PEVNTOSR4 (rw) register accessor: desc PEVNTOSR4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntosr4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntosr4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntosr4`] module"]
#[doc(alias = "PEVNTOSR4")]
pub type Pevntosr4 = crate::Reg<pevntosr4::Pevntosr4Spec>;
#[doc = "desc PEVNTOSR4"]
pub mod pevntosr4;
#[doc = "PEVNTRISR4 (rw) register accessor: desc PEVNTRISR4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntrisr4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntrisr4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntrisr4`] module"]
#[doc(alias = "PEVNTRISR4")]
pub type Pevntrisr4 = crate::Reg<pevntrisr4::Pevntrisr4Spec>;
#[doc = "desc PEVNTRISR4"]
pub mod pevntrisr4;
#[doc = "PEVNTFAL4 (rw) register accessor: desc PEVNTFAL4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntfal4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntfal4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntfal4`] module"]
#[doc(alias = "PEVNTFAL4")]
pub type Pevntfal4 = crate::Reg<pevntfal4::Pevntfal4Spec>;
#[doc = "desc PEVNTFAL4"]
pub mod pevntfal4;
#[doc = "PEVNTNFCR (rw) register accessor: desc PEVNTNFCR\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntnfcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntnfcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pevntnfcr`] module"]
#[doc(alias = "PEVNTNFCR")]
pub type Pevntnfcr = crate::Reg<pevntnfcr::PevntnfcrSpec>;
#[doc = "desc PEVNTNFCR"]
pub mod pevntnfcr;
