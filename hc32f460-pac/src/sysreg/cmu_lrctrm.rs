#[doc = "Register `CMU_LRCTRM` reader"]
pub type R = crate::R<CmuLrctrmSpec>;
#[doc = "Register `CMU_LRCTRM` writer"]
pub type W = crate::W<CmuLrctrmSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc CMU_LRCTRM\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_lrctrm::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_lrctrm::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuLrctrmSpec;
impl crate::RegisterSpec for CmuLrctrmSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_lrctrm::R`](R) reader structure"]
impl crate::Readable for CmuLrctrmSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_lrctrm::W`](W) writer structure"]
impl crate::Writable for CmuLrctrmSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_LRCTRM to value 0"]
impl crate::Resettable for CmuLrctrmSpec {}
