#[doc = "Register `CMU_PERICKSEL` reader"]
pub type R = crate::R<CmuPerickselSpec>;
#[doc = "Register `CMU_PERICKSEL` writer"]
pub type W = crate::W<CmuPerickselSpec>;
#[doc = "Field `PERICKSEL` reader - desc PERICKSEL"]
pub type PerickselR = crate::FieldReader;
#[doc = "Field `PERICKSEL` writer - desc PERICKSEL"]
pub type PerickselW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - desc PERICKSEL"]
    #[inline(always)]
    pub fn pericksel(&self) -> PerickselR {
        PerickselR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - desc PERICKSEL"]
    #[inline(always)]
    pub fn pericksel(&mut self) -> PerickselW<'_, CmuPerickselSpec> {
        PerickselW::new(self, 0)
    }
}
#[doc = "desc CMU_PERICKSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_pericksel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_pericksel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuPerickselSpec;
impl crate::RegisterSpec for CmuPerickselSpec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`cmu_pericksel::R`](R) reader structure"]
impl crate::Readable for CmuPerickselSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_pericksel::W`](W) writer structure"]
impl crate::Writable for CmuPerickselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_PERICKSEL to value 0"]
impl crate::Resettable for CmuPerickselSpec {}
