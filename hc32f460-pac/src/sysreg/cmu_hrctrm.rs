#[doc = "Register `CMU_HRCTRM` reader"]
pub type R = crate::R<CmuHrctrmSpec>;
#[doc = "Register `CMU_HRCTRM` writer"]
pub type W = crate::W<CmuHrctrmSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc CMU_HRCTRM\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_hrctrm::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_hrctrm::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuHrctrmSpec;
impl crate::RegisterSpec for CmuHrctrmSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_hrctrm::R`](R) reader structure"]
impl crate::Readable for CmuHrctrmSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_hrctrm::W`](W) writer structure"]
impl crate::Writable for CmuHrctrmSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_HRCTRM to value 0"]
impl crate::Resettable for CmuHrctrmSpec {}
