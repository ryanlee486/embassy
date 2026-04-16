#[doc = "Register `CMU_XTALSTDSR` reader"]
pub type R = crate::R<CmuXtalstdsrSpec>;
#[doc = "Register `CMU_XTALSTDSR` writer"]
pub type W = crate::W<CmuXtalstdsrSpec>;
#[doc = "Field `XTALSTDF` reader - desc XTALSTDF"]
pub type XtalstdfR = crate::BitReader;
#[doc = "Field `XTALSTDF` writer - desc XTALSTDF"]
pub type XtalstdfW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc XTALSTDF"]
    #[inline(always)]
    pub fn xtalstdf(&self) -> XtalstdfR {
        XtalstdfR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc XTALSTDF"]
    #[inline(always)]
    pub fn xtalstdf(&mut self) -> XtalstdfW<'_, CmuXtalstdsrSpec> {
        XtalstdfW::new(self, 0)
    }
}
#[doc = "desc CMU_XTALSTDSR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtalstdsr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtalstdsr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuXtalstdsrSpec;
impl crate::RegisterSpec for CmuXtalstdsrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_xtalstdsr::R`](R) reader structure"]
impl crate::Readable for CmuXtalstdsrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_xtalstdsr::W`](W) writer structure"]
impl crate::Writable for CmuXtalstdsrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_XTALSTDSR to value 0"]
impl crate::Resettable for CmuXtalstdsrSpec {}
