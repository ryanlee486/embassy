#[doc = "Register `CMU_XTAL32CR` reader"]
pub type R = crate::R<CmuXtal32crSpec>;
#[doc = "Register `CMU_XTAL32CR` writer"]
pub type W = crate::W<CmuXtal32crSpec>;
#[doc = "Field `XTAL32STP` reader - desc XTAL32STP"]
pub type Xtal32stpR = crate::BitReader;
#[doc = "Field `XTAL32STP` writer - desc XTAL32STP"]
pub type Xtal32stpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc XTAL32STP"]
    #[inline(always)]
    pub fn xtal32stp(&self) -> Xtal32stpR {
        Xtal32stpR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc XTAL32STP"]
    #[inline(always)]
    pub fn xtal32stp(&mut self) -> Xtal32stpW<'_, CmuXtal32crSpec> {
        Xtal32stpW::new(self, 0)
    }
}
#[doc = "desc CMU_XTAL32CR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_xtal32cr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_xtal32cr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuXtal32crSpec;
impl crate::RegisterSpec for CmuXtal32crSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_xtal32cr::R`](R) reader structure"]
impl crate::Readable for CmuXtal32crSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_xtal32cr::W`](W) writer structure"]
impl crate::Writable for CmuXtal32crSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_XTAL32CR to value 0"]
impl crate::Resettable for CmuXtal32crSpec {}
