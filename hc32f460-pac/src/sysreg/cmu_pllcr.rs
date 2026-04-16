#[doc = "Register `CMU_PLLCR` reader"]
pub type R = crate::R<CmuPllcrSpec>;
#[doc = "Register `CMU_PLLCR` writer"]
pub type W = crate::W<CmuPllcrSpec>;
#[doc = "Field `MPLLOFF` reader - desc MPLLOFF"]
pub type MplloffR = crate::BitReader;
#[doc = "Field `MPLLOFF` writer - desc MPLLOFF"]
pub type MplloffW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc MPLLOFF"]
    #[inline(always)]
    pub fn mplloff(&self) -> MplloffR {
        MplloffR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc MPLLOFF"]
    #[inline(always)]
    pub fn mplloff(&mut self) -> MplloffW<'_, CmuPllcrSpec> {
        MplloffW::new(self, 0)
    }
}
#[doc = "desc CMU_PLLCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_pllcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_pllcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuPllcrSpec;
impl crate::RegisterSpec for CmuPllcrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_pllcr::R`](R) reader structure"]
impl crate::Readable for CmuPllcrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_pllcr::W`](W) writer structure"]
impl crate::Writable for CmuPllcrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_PLLCR to value 0x01"]
impl crate::Resettable for CmuPllcrSpec {
    const RESET_VALUE: u8 = 0x01;
}
