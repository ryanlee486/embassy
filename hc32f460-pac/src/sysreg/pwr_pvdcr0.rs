#[doc = "Register `PWR_PVDCR0` reader"]
pub type R = crate::R<PwrPvdcr0Spec>;
#[doc = "Register `PWR_PVDCR0` writer"]
pub type W = crate::W<PwrPvdcr0Spec>;
#[doc = "Field `EXVCCINEN` reader - desc EXVCCINEN"]
pub type ExvccinenR = crate::BitReader;
#[doc = "Field `EXVCCINEN` writer - desc EXVCCINEN"]
pub type ExvccinenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PVD1EN` reader - desc PVD1EN"]
pub type Pvd1enR = crate::BitReader;
#[doc = "Field `PVD1EN` writer - desc PVD1EN"]
pub type Pvd1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PVD2EN` reader - desc PVD2EN"]
pub type Pvd2enR = crate::BitReader;
#[doc = "Field `PVD2EN` writer - desc PVD2EN"]
pub type Pvd2enW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc EXVCCINEN"]
    #[inline(always)]
    pub fn exvccinen(&self) -> ExvccinenR {
        ExvccinenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 5 - desc PVD1EN"]
    #[inline(always)]
    pub fn pvd1en(&self) -> Pvd1enR {
        Pvd1enR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - desc PVD2EN"]
    #[inline(always)]
    pub fn pvd2en(&self) -> Pvd2enR {
        Pvd2enR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc EXVCCINEN"]
    #[inline(always)]
    pub fn exvccinen(&mut self) -> ExvccinenW<'_, PwrPvdcr0Spec> {
        ExvccinenW::new(self, 0)
    }
    #[doc = "Bit 5 - desc PVD1EN"]
    #[inline(always)]
    pub fn pvd1en(&mut self) -> Pvd1enW<'_, PwrPvdcr0Spec> {
        Pvd1enW::new(self, 5)
    }
    #[doc = "Bit 6 - desc PVD2EN"]
    #[inline(always)]
    pub fn pvd2en(&mut self) -> Pvd2enW<'_, PwrPvdcr0Spec> {
        Pvd2enW::new(self, 6)
    }
}
#[doc = "desc PWR_PVDCR0\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pvdcr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pvdcr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrPvdcr0Spec;
impl crate::RegisterSpec for PwrPvdcr0Spec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`pwr_pvdcr0::R`](R) reader structure"]
impl crate::Readable for PwrPvdcr0Spec {}
#[doc = "`write(|w| ..)` method takes [`pwr_pvdcr0::W`](W) writer structure"]
impl crate::Writable for PwrPvdcr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_PVDCR0 to value 0"]
impl crate::Resettable for PwrPvdcr0Spec {}
