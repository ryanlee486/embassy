#[doc = "Register `CMU_CKSWR` reader"]
pub type R = crate::R<CmuCkswrSpec>;
#[doc = "Register `CMU_CKSWR` writer"]
pub type W = crate::W<CmuCkswrSpec>;
#[doc = "Field `CKSW` reader - desc CKSW"]
pub type CkswR = crate::FieldReader;
#[doc = "Field `CKSW` writer - desc CKSW"]
pub type CkswW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - desc CKSW"]
    #[inline(always)]
    pub fn cksw(&self) -> CkswR {
        CkswR::new(self.bits & 7)
    }
}
impl W {
    #[doc = "Bits 0:2 - desc CKSW"]
    #[inline(always)]
    pub fn cksw(&mut self) -> CkswW<'_, CmuCkswrSpec> {
        CkswW::new(self, 0)
    }
}
#[doc = "desc CMU_CKSWR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_ckswr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_ckswr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuCkswrSpec;
impl crate::RegisterSpec for CmuCkswrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_ckswr::R`](R) reader structure"]
impl crate::Readable for CmuCkswrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_ckswr::W`](W) writer structure"]
impl crate::Writable for CmuCkswrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_CKSWR to value 0x01"]
impl crate::Resettable for CmuCkswrSpec {
    const RESET_VALUE: u8 = 0x01;
}
