#[doc = "Register `CMU_MRCTRM` reader"]
pub type R = crate::R<CmuMrctrmSpec>;
#[doc = "Register `CMU_MRCTRM` writer"]
pub type W = crate::W<CmuMrctrmSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc CMU_MRCTRM\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mrctrm::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mrctrm::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuMrctrmSpec;
impl crate::RegisterSpec for CmuMrctrmSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_mrctrm::R`](R) reader structure"]
impl crate::Readable for CmuMrctrmSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_mrctrm::W`](W) writer structure"]
impl crate::Writable for CmuMrctrmSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_MRCTRM to value 0"]
impl crate::Resettable for CmuMrctrmSpec {}
