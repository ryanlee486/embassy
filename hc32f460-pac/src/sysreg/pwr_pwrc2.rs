#[doc = "Register `PWR_PWRC2` reader"]
pub type R = crate::R<PwrPwrc2Spec>;
#[doc = "Register `PWR_PWRC2` writer"]
pub type W = crate::W<PwrPwrc2Spec>;
#[doc = "Field `DDAS` reader - desc DDAS"]
pub type DdasR = crate::FieldReader;
#[doc = "Field `DDAS` writer - desc DDAS"]
pub type DdasW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `DVS` reader - desc DVS"]
pub type DvsR = crate::FieldReader;
#[doc = "Field `DVS` writer - desc DVS"]
pub type DvsW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:3 - desc DDAS"]
    #[inline(always)]
    pub fn ddas(&self) -> DdasR {
        DdasR::new(self.bits & 0x0f)
    }
    #[doc = "Bits 4:5 - desc DVS"]
    #[inline(always)]
    pub fn dvs(&self) -> DvsR {
        DvsR::new((self.bits >> 4) & 3)
    }
}
impl W {
    #[doc = "Bits 0:3 - desc DDAS"]
    #[inline(always)]
    pub fn ddas(&mut self) -> DdasW<'_, PwrPwrc2Spec> {
        DdasW::new(self, 0)
    }
    #[doc = "Bits 4:5 - desc DVS"]
    #[inline(always)]
    pub fn dvs(&mut self) -> DvsW<'_, PwrPwrc2Spec> {
        DvsW::new(self, 4)
    }
}
#[doc = "desc PWR_PWRC2\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrPwrc2Spec;
impl crate::RegisterSpec for PwrPwrc2Spec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`pwr_pwrc2::R`](R) reader structure"]
impl crate::Readable for PwrPwrc2Spec {}
#[doc = "`write(|w| ..)` method takes [`pwr_pwrc2::W`](W) writer structure"]
impl crate::Writable for PwrPwrc2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_PWRC2 to value 0xff"]
impl crate::Resettable for PwrPwrc2Spec {
    const RESET_VALUE: u8 = 0xff;
}
