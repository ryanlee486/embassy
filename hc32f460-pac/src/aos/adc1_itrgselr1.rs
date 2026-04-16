#[doc = "Register `ADC1_ITRGSELR1` reader"]
pub type R = crate::R<Adc1Itrgselr1Spec>;
#[doc = "Register `ADC1_ITRGSELR1` writer"]
pub type W = crate::W<Adc1Itrgselr1Spec>;
#[doc = "Field `TRGSEL` reader - desc TRGSEL"]
pub type TrgselR = crate::FieldReader<u16>;
#[doc = "Field `TRGSEL` writer - desc TRGSEL"]
pub type TrgselW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `COMTRG_EN` reader - desc COMTRG_EN"]
pub type ComtrgEnR = crate::FieldReader;
#[doc = "Field `COMTRG_EN` writer - desc COMTRG_EN"]
pub type ComtrgEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:8 - desc TRGSEL"]
    #[inline(always)]
    pub fn trgsel(&self) -> TrgselR {
        TrgselR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 30:31 - desc COMTRG_EN"]
    #[inline(always)]
    pub fn comtrg_en(&self) -> ComtrgEnR {
        ComtrgEnR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:8 - desc TRGSEL"]
    #[inline(always)]
    pub fn trgsel(&mut self) -> TrgselW<'_, Adc1Itrgselr1Spec> {
        TrgselW::new(self, 0)
    }
    #[doc = "Bits 30:31 - desc COMTRG_EN"]
    #[inline(always)]
    pub fn comtrg_en(&mut self) -> ComtrgEnW<'_, Adc1Itrgselr1Spec> {
        ComtrgEnW::new(self, 30)
    }
}
#[doc = "desc ADC1_ITRGSELR1\n\nYou can [`read`](crate::Reg::read) this register and get [`adc1_itrgselr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`adc1_itrgselr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Adc1Itrgselr1Spec;
impl crate::RegisterSpec for Adc1Itrgselr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`adc1_itrgselr1::R`](R) reader structure"]
impl crate::Readable for Adc1Itrgselr1Spec {}
#[doc = "`write(|w| ..)` method takes [`adc1_itrgselr1::W`](W) writer structure"]
impl crate::Writable for Adc1Itrgselr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ADC1_ITRGSELR1 to value 0x01ff"]
impl crate::Resettable for Adc1Itrgselr1Spec {
    const RESET_VALUE: u32 = 0x01ff;
}
