#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    fcg0: Fcg0,
    fcg1: Fcg1,
    fcg2: Fcg2,
    fcg3: Fcg3,
    fcg0pc: Fcg0pc,
}
impl RegisterBlock {
    #[doc = "0x00 - desc FCG0"]
    #[inline(always)]
    pub const fn fcg0(&self) -> &Fcg0 {
        &self.fcg0
    }
    #[doc = "0x04 - desc FCG1"]
    #[inline(always)]
    pub const fn fcg1(&self) -> &Fcg1 {
        &self.fcg1
    }
    #[doc = "0x08 - desc FCG2"]
    #[inline(always)]
    pub const fn fcg2(&self) -> &Fcg2 {
        &self.fcg2
    }
    #[doc = "0x0c - desc FCG3"]
    #[inline(always)]
    pub const fn fcg3(&self) -> &Fcg3 {
        &self.fcg3
    }
    #[doc = "0x10 - desc FCG0PC"]
    #[inline(always)]
    pub const fn fcg0pc(&self) -> &Fcg0pc {
        &self.fcg0pc
    }
}
#[doc = "FCG0 (rw) register accessor: desc FCG0\n\nYou can [`read`](crate::Reg::read) this register and get [`fcg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fcg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcg0`] module"]
#[doc(alias = "FCG0")]
pub type Fcg0 = crate::Reg<fcg0::Fcg0Spec>;
#[doc = "desc FCG0"]
pub mod fcg0;
#[doc = "FCG1 (rw) register accessor: desc FCG1\n\nYou can [`read`](crate::Reg::read) this register and get [`fcg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fcg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcg1`] module"]
#[doc(alias = "FCG1")]
pub type Fcg1 = crate::Reg<fcg1::Fcg1Spec>;
#[doc = "desc FCG1"]
pub mod fcg1;
#[doc = "FCG2 (rw) register accessor: desc FCG2\n\nYou can [`read`](crate::Reg::read) this register and get [`fcg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fcg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcg2`] module"]
#[doc(alias = "FCG2")]
pub type Fcg2 = crate::Reg<fcg2::Fcg2Spec>;
#[doc = "desc FCG2"]
pub mod fcg2;
#[doc = "FCG3 (rw) register accessor: desc FCG3\n\nYou can [`read`](crate::Reg::read) this register and get [`fcg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fcg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcg3`] module"]
#[doc(alias = "FCG3")]
pub type Fcg3 = crate::Reg<fcg3::Fcg3Spec>;
#[doc = "desc FCG3"]
pub mod fcg3;
#[doc = "FCG0PC (rw) register accessor: desc FCG0PC\n\nYou can [`read`](crate::Reg::read) this register and get [`fcg0pc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fcg0pc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fcg0pc`] module"]
#[doc(alias = "FCG0PC")]
pub type Fcg0pc = crate::Reg<fcg0pc::Fcg0pcSpec>;
#[doc = "desc FCG0PC"]
pub mod fcg0pc;
