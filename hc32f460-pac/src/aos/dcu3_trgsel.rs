#[doc = "Register `DCU3_TRGSEL` reader"]
pub type R = crate::R<Dcu3TrgselSpec>;
#[doc = "Register `DCU3_TRGSEL` writer"]
pub type W = crate::W<Dcu3TrgselSpec>;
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
    pub fn trgsel(&mut self) -> TrgselW<'_, Dcu3TrgselSpec> {
        TrgselW::new(self, 0)
    }
    #[doc = "Bits 30:31 - desc COMTRG_EN"]
    #[inline(always)]
    pub fn comtrg_en(&mut self) -> ComtrgEnW<'_, Dcu3TrgselSpec> {
        ComtrgEnW::new(self, 30)
    }
}
#[doc = "desc DCU3_TRGSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`dcu3_trgsel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcu3_trgsel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcu3TrgselSpec;
impl crate::RegisterSpec for Dcu3TrgselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcu3_trgsel::R`](R) reader structure"]
impl crate::Readable for Dcu3TrgselSpec {}
#[doc = "`write(|w| ..)` method takes [`dcu3_trgsel::W`](W) writer structure"]
impl crate::Writable for Dcu3TrgselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DCU3_TRGSEL to value 0x01ff"]
impl crate::Resettable for Dcu3TrgselSpec {
    const RESET_VALUE: u32 = 0x01ff;
}
