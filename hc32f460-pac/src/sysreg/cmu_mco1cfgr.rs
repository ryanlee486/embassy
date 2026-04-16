#[doc = "Register `CMU_MCO1CFGR` reader"]
pub type R = crate::R<CmuMco1cfgrSpec>;
#[doc = "Register `CMU_MCO1CFGR` writer"]
pub type W = crate::W<CmuMco1cfgrSpec>;
#[doc = "Field `MCO1SEL` reader - desc MCO1SEL"]
pub type Mco1selR = crate::FieldReader;
#[doc = "Field `MCO1SEL` writer - desc MCO1SEL"]
pub type Mco1selW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `MCO1DIV` reader - desc MCO1DIV"]
pub type Mco1divR = crate::FieldReader;
#[doc = "Field `MCO1DIV` writer - desc MCO1DIV"]
pub type Mco1divW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `MCO1EN` reader - desc MCO1EN"]
pub type Mco1enR = crate::BitReader;
#[doc = "Field `MCO1EN` writer - desc MCO1EN"]
pub type Mco1enW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - desc MCO1SEL"]
    #[inline(always)]
    pub fn mco1sel(&self) -> Mco1selR {
        Mco1selR::new(self.bits & 0x0f)
    }
    #[doc = "Bits 4:6 - desc MCO1DIV"]
    #[inline(always)]
    pub fn mco1div(&self) -> Mco1divR {
        Mco1divR::new((self.bits >> 4) & 7)
    }
    #[doc = "Bit 7 - desc MCO1EN"]
    #[inline(always)]
    pub fn mco1en(&self) -> Mco1enR {
        Mco1enR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - desc MCO1SEL"]
    #[inline(always)]
    pub fn mco1sel(&mut self) -> Mco1selW<'_, CmuMco1cfgrSpec> {
        Mco1selW::new(self, 0)
    }
    #[doc = "Bits 4:6 - desc MCO1DIV"]
    #[inline(always)]
    pub fn mco1div(&mut self) -> Mco1divW<'_, CmuMco1cfgrSpec> {
        Mco1divW::new(self, 4)
    }
    #[doc = "Bit 7 - desc MCO1EN"]
    #[inline(always)]
    pub fn mco1en(&mut self) -> Mco1enW<'_, CmuMco1cfgrSpec> {
        Mco1enW::new(self, 7)
    }
}
#[doc = "desc CMU_MCO1CFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mco1cfgr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mco1cfgr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuMco1cfgrSpec;
impl crate::RegisterSpec for CmuMco1cfgrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_mco1cfgr::R`](R) reader structure"]
impl crate::Readable for CmuMco1cfgrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_mco1cfgr::W`](W) writer structure"]
impl crate::Writable for CmuMco1cfgrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_MCO1CFGR to value 0"]
impl crate::Resettable for CmuMco1cfgrSpec {}
