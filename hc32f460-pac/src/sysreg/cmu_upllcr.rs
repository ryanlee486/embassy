#[doc = "Register `CMU_UPLLCR` reader"]
pub type R = crate::R<CmuUpllcrSpec>;
#[doc = "Register `CMU_UPLLCR` writer"]
pub type W = crate::W<CmuUpllcrSpec>;
#[doc = "Field `UPLLOFF` reader - desc UPLLOFF"]
pub type UplloffR = crate::BitReader;
#[doc = "Field `UPLLOFF` writer - desc UPLLOFF"]
pub type UplloffW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc UPLLOFF"]
    #[inline(always)]
    pub fn uplloff(&self) -> UplloffR {
        UplloffR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc UPLLOFF"]
    #[inline(always)]
    pub fn uplloff(&mut self) -> UplloffW<'_, CmuUpllcrSpec> {
        UplloffW::new(self, 0)
    }
}
#[doc = "desc CMU_UPLLCR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_upllcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_upllcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuUpllcrSpec;
impl crate::RegisterSpec for CmuUpllcrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_upllcr::R`](R) reader structure"]
impl crate::Readable for CmuUpllcrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_upllcr::W`](W) writer structure"]
impl crate::Writable for CmuUpllcrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_UPLLCR to value 0x01"]
impl crate::Resettable for CmuUpllcrSpec {
    const RESET_VALUE: u8 = 0x01;
}
