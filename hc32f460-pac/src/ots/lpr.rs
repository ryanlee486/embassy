#[doc = "Register `LPR` reader"]
pub type R = crate::R<LprSpec>;
#[doc = "Field `TSOFS` reader - desc TSOFS"]
pub type TsofsR = crate::FieldReader;
#[doc = "Field `TSSLP` reader - desc TSSLP"]
pub type TsslpR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:7 - desc TSOFS"]
    #[inline(always)]
    pub fn tsofs(&self) -> TsofsR {
        TsofsR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:31 - desc TSSLP"]
    #[inline(always)]
    pub fn tsslp(&self) -> TsslpR {
        TsslpR::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
#[doc = "desc LPR\n\nYou can [`read`](crate::Reg::read) this register and get [`lpr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LprSpec;
impl crate::RegisterSpec for LprSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lpr::R`](R) reader structure"]
impl crate::Readable for LprSpec {}
#[doc = "`reset()` method sets LPR to value 0xffff_ffff"]
impl crate::Resettable for LprSpec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
