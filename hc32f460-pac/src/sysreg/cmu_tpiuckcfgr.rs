#[doc = "Register `CMU_TPIUCKCFGR` reader"]
pub type R = crate::R<CmuTpiuckcfgrSpec>;
#[doc = "Register `CMU_TPIUCKCFGR` writer"]
pub type W = crate::W<CmuTpiuckcfgrSpec>;
#[doc = "Field `TPIUCKS` reader - desc TPIUCKS"]
pub type TpiucksR = crate::FieldReader;
#[doc = "Field `TPIUCKS` writer - desc TPIUCKS"]
pub type TpiucksW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `TPIUCKOE` reader - desc TPIUCKOE"]
pub type TpiuckoeR = crate::BitReader;
#[doc = "Field `TPIUCKOE` writer - desc TPIUCKOE"]
pub type TpiuckoeW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - desc TPIUCKS"]
    #[inline(always)]
    pub fn tpiucks(&self) -> TpiucksR {
        TpiucksR::new(self.bits & 3)
    }
    #[doc = "Bit 7 - desc TPIUCKOE"]
    #[inline(always)]
    pub fn tpiuckoe(&self) -> TpiuckoeR {
        TpiuckoeR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - desc TPIUCKS"]
    #[inline(always)]
    pub fn tpiucks(&mut self) -> TpiucksW<'_, CmuTpiuckcfgrSpec> {
        TpiucksW::new(self, 0)
    }
    #[doc = "Bit 7 - desc TPIUCKOE"]
    #[inline(always)]
    pub fn tpiuckoe(&mut self) -> TpiuckoeW<'_, CmuTpiuckcfgrSpec> {
        TpiuckoeW::new(self, 7)
    }
}
#[doc = "desc CMU_TPIUCKCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_tpiuckcfgr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_tpiuckcfgr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuTpiuckcfgrSpec;
impl crate::RegisterSpec for CmuTpiuckcfgrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_tpiuckcfgr::R`](R) reader structure"]
impl crate::Readable for CmuTpiuckcfgrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_tpiuckcfgr::W`](W) writer structure"]
impl crate::Writable for CmuTpiuckcfgrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_TPIUCKCFGR to value 0"]
impl crate::Resettable for CmuTpiuckcfgrSpec {}
