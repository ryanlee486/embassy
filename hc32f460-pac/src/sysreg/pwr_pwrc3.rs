#[doc = "Register `PWR_PWRC3` reader"]
pub type R = crate::R<PwrPwrc3Spec>;
#[doc = "Register `PWR_PWRC3` writer"]
pub type W = crate::W<PwrPwrc3Spec>;
#[doc = "Field `PDTS` reader - desc PDTS"]
pub type PdtsR = crate::BitReader;
#[doc = "Field `PDTS` writer - desc PDTS"]
pub type PdtsW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2 - desc PDTS"]
    #[inline(always)]
    pub fn pdts(&self) -> PdtsR {
        PdtsR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 2 - desc PDTS"]
    #[inline(always)]
    pub fn pdts(&mut self) -> PdtsW<'_, PwrPwrc3Spec> {
        PdtsW::new(self, 2)
    }
}
#[doc = "desc PWR_PWRC3\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrPwrc3Spec;
impl crate::RegisterSpec for PwrPwrc3Spec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`pwr_pwrc3::R`](R) reader structure"]
impl crate::Readable for PwrPwrc3Spec {}
#[doc = "`write(|w| ..)` method takes [`pwr_pwrc3::W`](W) writer structure"]
impl crate::Writable for PwrPwrc3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_PWRC3 to value 0x07"]
impl crate::Resettable for PwrPwrc3Spec {
    const RESET_VALUE: u8 = 0x07;
}
