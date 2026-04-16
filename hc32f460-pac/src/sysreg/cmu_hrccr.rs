#[doc = "Register `CMU_HRCCR` reader"]
pub type R = crate::R<CmuHrccrSpec>;
#[doc = "Register `CMU_HRCCR` writer"]
pub type W = crate::W<CmuHrccrSpec>;
#[doc = "Field `HRCSTP` reader - desc HRCSTP"]
pub type HrcstpR = crate::BitReader;
#[doc = "Field `HRCSTP` writer - desc HRCSTP"]
pub type HrcstpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc HRCSTP"]
    #[inline(always)]
    pub fn hrcstp(&self) -> HrcstpR {
        HrcstpR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc HRCSTP"]
    #[inline(always)]
    pub fn hrcstp(&mut self) -> HrcstpW<'_, CmuHrccrSpec> {
        HrcstpW::new(self, 0)
    }
}
#[doc = "desc CMU_HRCCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_hrccr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_hrccr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuHrccrSpec;
impl crate::RegisterSpec for CmuHrccrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_hrccr::R`](R) reader structure"]
impl crate::Readable for CmuHrccrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_hrccr::W`](W) writer structure"]
impl crate::Writable for CmuHrccrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_HRCCR to value 0x01"]
impl crate::Resettable for CmuHrccrSpec {
    const RESET_VALUE: u8 = 0x01;
}
