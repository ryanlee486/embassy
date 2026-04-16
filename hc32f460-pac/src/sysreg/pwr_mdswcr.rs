#[doc = "Register `PWR_MDSWCR` reader"]
pub type R = crate::R<PwrMdswcrSpec>;
#[doc = "Register `PWR_MDSWCR` writer"]
pub type W = crate::W<PwrMdswcrSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc PWR_MDSWCR\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_mdswcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_mdswcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrMdswcrSpec;
impl crate::RegisterSpec for PwrMdswcrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`pwr_mdswcr::R`](R) reader structure"]
impl crate::Readable for PwrMdswcrSpec {}
#[doc = "`write(|w| ..)` method takes [`pwr_mdswcr::W`](W) writer structure"]
impl crate::Writable for PwrMdswcrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_MDSWCR to value 0"]
impl crate::Resettable for PwrMdswcrSpec {}
