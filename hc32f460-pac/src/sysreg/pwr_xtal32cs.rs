#[doc = "Register `PWR_XTAL32CS` reader"]
pub type R = crate::R<PwrXtal32csSpec>;
#[doc = "Register `PWR_XTAL32CS` writer"]
pub type W = crate::W<PwrXtal32csSpec>;
#[doc = "Field `CSDIS` reader - desc CSDIS"]
pub type CsdisR = crate::BitReader;
#[doc = "Field `CSDIS` writer - desc CSDIS"]
pub type CsdisW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 7 - desc CSDIS"]
    #[inline(always)]
    pub fn csdis(&self) -> CsdisR {
        CsdisR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 7 - desc CSDIS"]
    #[inline(always)]
    pub fn csdis(&mut self) -> CsdisW<'_, PwrXtal32csSpec> {
        CsdisW::new(self, 7)
    }
}
#[doc = "desc PWR_XTAL32CS\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_xtal32cs::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_xtal32cs::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrXtal32csSpec;
impl crate::RegisterSpec for PwrXtal32csSpec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`pwr_xtal32cs::R`](R) reader structure"]
impl crate::Readable for PwrXtal32csSpec {}
#[doc = "`write(|w| ..)` method takes [`pwr_xtal32cs::W`](W) writer structure"]
impl crate::Writable for PwrXtal32csSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_XTAL32CS to value 0x02"]
impl crate::Resettable for PwrXtal32csSpec {
    const RESET_VALUE: u8 = 0x02;
}
