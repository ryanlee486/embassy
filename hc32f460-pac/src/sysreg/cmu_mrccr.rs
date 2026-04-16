#[doc = "Register `CMU_MRCCR` reader"]
pub type R = crate::R<CmuMrccrSpec>;
#[doc = "Register `CMU_MRCCR` writer"]
pub type W = crate::W<CmuMrccrSpec>;
#[doc = "Field `MRCSTP` reader - desc MRCSTP"]
pub type MrcstpR = crate::BitReader;
#[doc = "Field `MRCSTP` writer - desc MRCSTP"]
pub type MrcstpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc MRCSTP"]
    #[inline(always)]
    pub fn mrcstp(&self) -> MrcstpR {
        MrcstpR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc MRCSTP"]
    #[inline(always)]
    pub fn mrcstp(&mut self) -> MrcstpW<'_, CmuMrccrSpec> {
        MrcstpW::new(self, 0)
    }
}
#[doc = "desc CMU_MRCCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mrccr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mrccr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuMrccrSpec;
impl crate::RegisterSpec for CmuMrccrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_mrccr::R`](R) reader structure"]
impl crate::Readable for CmuMrccrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_mrccr::W`](W) writer structure"]
impl crate::Writable for CmuMrccrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_MRCCR to value 0x80"]
impl crate::Resettable for CmuMrccrSpec {
    const RESET_VALUE: u8 = 0x80;
}
