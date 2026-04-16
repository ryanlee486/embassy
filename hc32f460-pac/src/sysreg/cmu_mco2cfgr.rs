#[doc = "Register `CMU_MCO2CFGR` reader"]
pub type R = crate::R<CmuMco2cfgrSpec>;
#[doc = "Register `CMU_MCO2CFGR` writer"]
pub type W = crate::W<CmuMco2cfgrSpec>;
#[doc = "Field `MCO2SEL` reader - desc MCO2SEL"]
pub type Mco2selR = crate::FieldReader;
#[doc = "Field `MCO2SEL` writer - desc MCO2SEL"]
pub type Mco2selW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `MCO2DIV` reader - desc MCO2DIV"]
pub type Mco2divR = crate::FieldReader;
#[doc = "Field `MCO2DIV` writer - desc MCO2DIV"]
pub type Mco2divW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `MCO2EN` reader - desc MCO2EN"]
pub type Mco2enR = crate::BitReader;
#[doc = "Field `MCO2EN` writer - desc MCO2EN"]
pub type Mco2enW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - desc MCO2SEL"]
    #[inline(always)]
    pub fn mco2sel(&self) -> Mco2selR {
        Mco2selR::new(self.bits & 0x0f)
    }
    #[doc = "Bits 4:6 - desc MCO2DIV"]
    #[inline(always)]
    pub fn mco2div(&self) -> Mco2divR {
        Mco2divR::new((self.bits >> 4) & 7)
    }
    #[doc = "Bit 7 - desc MCO2EN"]
    #[inline(always)]
    pub fn mco2en(&self) -> Mco2enR {
        Mco2enR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - desc MCO2SEL"]
    #[inline(always)]
    pub fn mco2sel(&mut self) -> Mco2selW<'_, CmuMco2cfgrSpec> {
        Mco2selW::new(self, 0)
    }
    #[doc = "Bits 4:6 - desc MCO2DIV"]
    #[inline(always)]
    pub fn mco2div(&mut self) -> Mco2divW<'_, CmuMco2cfgrSpec> {
        Mco2divW::new(self, 4)
    }
    #[doc = "Bit 7 - desc MCO2EN"]
    #[inline(always)]
    pub fn mco2en(&mut self) -> Mco2enW<'_, CmuMco2cfgrSpec> {
        Mco2enW::new(self, 7)
    }
}
#[doc = "desc CMU_MCO2CFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_mco2cfgr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_mco2cfgr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuMco2cfgrSpec;
impl crate::RegisterSpec for CmuMco2cfgrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_mco2cfgr::R`](R) reader structure"]
impl crate::Readable for CmuMco2cfgrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_mco2cfgr::W`](W) writer structure"]
impl crate::Writable for CmuMco2cfgrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_MCO2CFGR to value 0"]
impl crate::Resettable for CmuMco2cfgrSpec {}
