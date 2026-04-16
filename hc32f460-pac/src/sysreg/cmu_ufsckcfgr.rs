#[doc = "Register `CMU_UFSCKCFGR` reader"]
pub type R = crate::R<CmuUfsckcfgrSpec>;
#[doc = "Register `CMU_UFSCKCFGR` writer"]
pub type W = crate::W<CmuUfsckcfgrSpec>;
#[doc = "Field `USBCKS` reader - desc USBCKS"]
pub type UsbcksR = crate::FieldReader;
#[doc = "Field `USBCKS` writer - desc USBCKS"]
pub type UsbcksW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 4:7 - desc USBCKS"]
    #[inline(always)]
    pub fn usbcks(&self) -> UsbcksR {
        UsbcksR::new((self.bits >> 4) & 0x0f)
    }
}
impl W {
    #[doc = "Bits 4:7 - desc USBCKS"]
    #[inline(always)]
    pub fn usbcks(&mut self) -> UsbcksW<'_, CmuUfsckcfgrSpec> {
        UsbcksW::new(self, 4)
    }
}
#[doc = "desc CMU_UFSCKCFGR\n\nYou can [`read`](crate::Reg::read) this register and get [`cmu_ufsckcfgr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmu_ufsckcfgr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmuUfsckcfgrSpec;
impl crate::RegisterSpec for CmuUfsckcfgrSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`cmu_ufsckcfgr::R`](R) reader structure"]
impl crate::Readable for CmuUfsckcfgrSpec {}
#[doc = "`write(|w| ..)` method takes [`cmu_ufsckcfgr::W`](W) writer structure"]
impl crate::Writable for CmuUfsckcfgrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CMU_UFSCKCFGR to value 0x40"]
impl crate::Resettable for CmuUfsckcfgrSpec {
    const RESET_VALUE: u8 = 0x40;
}
