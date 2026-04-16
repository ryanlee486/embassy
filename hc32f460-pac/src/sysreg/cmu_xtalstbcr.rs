#[doc = "Register `CMU_XTALSTBCR` reader"]
pub type R = crate::R<CmuXtalstbcrSpec>;
#[doc = "Register `CMU_XTALSTBCR` writer"]
pub type W = crate::W<CmuXtalstbcrSpec>;
#[doc = "Field `XTALSTB` reader - desc XTALSTB"]
pub type XtalstbR = crate::FieldReader;
#[doc = "Field `XTALSTB` writer - desc XTALSTB"]
pub type XtalstbW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - desc XTALSTB"]
    #[inline(always)]
    pub fn xtalstb(&self) -> XtalstbR {
        XtalstbR::new(self.bits & 0x0f)
    }
}
impl W {
    #[doc = "Bits 0:3 - desc XTALSTB"]
    #[inline(always)]
    pub fn xtalstb(&mut self) -> XtalstbW<'_, CmuXtalstbcrSpec> {
        XtalstbW::new(self, 0)
    }
}
#[doc = "desc CMU_XTALSTBCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtalstbcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtalstbcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuXtalstbcrSpec;
impl crate::RegisterSpec for CmuXtalstbcrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_xtalstbcr::R`](R) reader structure"]
impl crate::Readable for CmuXtalstbcrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_xtalstbcr::W`](W) writer structure"]
impl crate::Writable for CmuXtalstbcrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_XTALSTBCR to value 0x05"]
impl crate::Resettable for CmuXtalstbcrSpec {
    const RESET_VALUE: u8 = 0x05;
}
