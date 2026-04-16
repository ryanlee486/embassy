#[doc = "Register `HPRT` reader"]
pub type R = crate::R<HprtSpec>;
#[doc = "Field `PCSTS` reader - desc PCSTS"]
pub type PcstsR = crate::BitReader;
#[doc = "Field `PCDET` reader - desc PCDET"]
pub type PcdetR = crate::BitReader;
#[doc = "Field `PENA` reader - desc PENA"]
pub type PenaR = crate::BitReader;
#[doc = "Field `PENCHNG` reader - desc PENCHNG"]
pub type PenchngR = crate::BitReader;
#[doc = "Field `PRES` reader - desc PRES"]
pub type PresR = crate::BitReader;
#[doc = "Field `PSUSP` reader - desc PSUSP"]
pub type PsuspR = crate::BitReader;
#[doc = "Field `PRST` reader - desc PRST"]
pub type PrstR = crate::BitReader;
#[doc = "Field `PLSTS` reader - desc PLSTS"]
pub type PlstsR = crate::FieldReader;
#[doc = "Field `PWPR` reader - desc PWPR"]
pub type PwprR = crate::BitReader;
#[doc = "Field `PSPD` reader - desc PSPD"]
pub type PspdR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - desc PCSTS"]
    #[inline(always)]
    pub fn pcsts(&self) -> PcstsR {
        PcstsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc PCDET"]
    #[inline(always)]
    pub fn pcdet(&self) -> PcdetR {
        PcdetR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc PENA"]
    #[inline(always)]
    pub fn pena(&self) -> PenaR {
        PenaR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc PENCHNG"]
    #[inline(always)]
    pub fn penchng(&self) -> PenchngR {
        PenchngR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 6 - desc PRES"]
    #[inline(always)]
    pub fn pres(&self) -> PresR {
        PresR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - desc PSUSP"]
    #[inline(always)]
    pub fn psusp(&self) -> PsuspR {
        PsuspR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - desc PRST"]
    #[inline(always)]
    pub fn prst(&self) -> PrstR {
        PrstR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 10:11 - desc PLSTS"]
    #[inline(always)]
    pub fn plsts(&self) -> PlstsR {
        PlstsR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - desc PWPR"]
    #[inline(always)]
    pub fn pwpr(&self) -> PwprR {
        PwprR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 17:18 - desc PSPD"]
    #[inline(always)]
    pub fn pspd(&self) -> PspdR {
        PspdR::new(((self.bits >> 17) & 3) as u8)
    }
}
#[doc = "desc HPRT\n\nYou can [`read`](crate::Reg::read) this register and get [`hprt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HprtSpec;
impl crate::RegisterSpec for HprtSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hprt::R`](R) reader structure"]
impl crate::Readable for HprtSpec {}
#[doc = "`reset()` method sets HPRT to value 0"]
impl crate::Resettable for HprtSpec {}
