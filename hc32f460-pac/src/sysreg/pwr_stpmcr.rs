#[doc = "Register `PWR_STPMCR` reader"]
pub type R = crate::R<PwrStpmcrSpec>;
#[doc = "Register `PWR_STPMCR` writer"]
pub type W = crate::W<PwrStpmcrSpec>;
#[doc = "Field `FLNWT` reader - desc FLNWT"]
pub type FlnwtR = crate::BitReader;
#[doc = "Field `FLNWT` writer - desc FLNWT"]
pub type FlnwtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CKSMRC` reader - desc CKSMRC"]
pub type CksmrcR = crate::BitReader;
#[doc = "Field `CKSMRC` writer - desc CKSMRC"]
pub type CksmrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STOP` reader - desc STOP"]
pub type StopR = crate::BitReader;
#[doc = "Field `STOP` writer - desc STOP"]
pub type StopW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc FLNWT"]
    #[inline(always)]
    pub fn flnwt(&self) -> FlnwtR {
        FlnwtR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc CKSMRC"]
    #[inline(always)]
    pub fn cksmrc(&self) -> CksmrcR {
        CksmrcR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 15 - desc STOP"]
    #[inline(always)]
    pub fn stop(&self) -> StopR {
        StopR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc FLNWT"]
    #[inline(always)]
    pub fn flnwt(&mut self) -> FlnwtW<'_, PwrStpmcrSpec> {
        FlnwtW::new(self, 0)
    }
    #[doc = "Bit 1 - desc CKSMRC"]
    #[inline(always)]
    pub fn cksmrc(&mut self) -> CksmrcW<'_, PwrStpmcrSpec> {
        CksmrcW::new(self, 1)
    }
    #[doc = "Bit 15 - desc STOP"]
    #[inline(always)]
    pub fn stop(&mut self) -> StopW<'_, PwrStpmcrSpec> {
        StopW::new(self, 15)
    }
}
#[doc = "desc PWR_STPMCR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_stpmcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_stpmcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrStpmcrSpec;
impl crate::RegisterSpec for PwrStpmcrSpec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`pwr_stpmcr::R`](R) reader structure"]
impl crate::Readable for PwrStpmcrSpec {}
#[doc = "`write(|w| ..)` method takes [`pwr_stpmcr::W`](W) writer structure"]
impl crate::Writable for PwrStpmcrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_STPMCR to value 0x4000"]
impl crate::Resettable for PwrStpmcrSpec {
    const RESET_VALUE: u16 = 0x4000;
}
