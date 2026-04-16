#[doc = "Register `PWR_RAMOPM` reader"]
pub type R = crate::R<PwrRamopmSpec>;
#[doc = "Register `PWR_RAMOPM` writer"]
pub type W = crate::W<PwrRamopmSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc PWR_RAMOPM\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_ramopm::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_ramopm::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrRamopmSpec;
impl crate::RegisterSpec for PwrRamopmSpec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`pwr_ramopm::R`](R) reader structure"]
impl crate::Readable for PwrRamopmSpec {}
#[doc = "`write(|w| ..)` method takes [`pwr_ramopm::W`](W) writer structure"]
impl crate::Writable for PwrRamopmSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_RAMOPM to value 0x8043"]
impl crate::Resettable for PwrRamopmSpec {
    const RESET_VALUE: u16 = 0x8043;
}
