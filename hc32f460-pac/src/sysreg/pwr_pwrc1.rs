#[doc = "Register `PWR_PWRC1` reader"]
pub type R = crate::R<PwrPwrc1Spec>;
#[doc = "Register `PWR_PWRC1` writer"]
pub type W = crate::W<PwrPwrc1Spec>;
#[doc = "Field `VPLLSD` reader - desc VPLLSD"]
pub type VpllsdR = crate::BitReader;
#[doc = "Field `VPLLSD` writer - desc VPLLSD"]
pub type VpllsdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VHRCSD` reader - desc VHRCSD"]
pub type VhrcsdR = crate::BitReader;
#[doc = "Field `VHRCSD` writer - desc VHRCSD"]
pub type VhrcsdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STPDAS` reader - desc STPDAS"]
pub type StpdasR = crate::FieldReader;
#[doc = "Field `STPDAS` writer - desc STPDAS"]
pub type StpdasW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0 - desc VPLLSD"]
    #[inline(always)]
    pub fn vpllsd(&self) -> VpllsdR {
        VpllsdR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc VHRCSD"]
    #[inline(always)]
    pub fn vhrcsd(&self) -> VhrcsdR {
        VhrcsdR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 6:7 - desc STPDAS"]
    #[inline(always)]
    pub fn stpdas(&self) -> StpdasR {
        StpdasR::new((self.bits >> 6) & 3)
    }
}
impl W {
    #[doc = "Bit 0 - desc VPLLSD"]
    #[inline(always)]
    pub fn vpllsd(&mut self) -> VpllsdW<'_, PwrPwrc1Spec> {
        VpllsdW::new(self, 0)
    }
    #[doc = "Bit 1 - desc VHRCSD"]
    #[inline(always)]
    pub fn vhrcsd(&mut self) -> VhrcsdW<'_, PwrPwrc1Spec> {
        VhrcsdW::new(self, 1)
    }
    #[doc = "Bits 6:7 - desc STPDAS"]
    #[inline(always)]
    pub fn stpdas(&mut self) -> StpdasW<'_, PwrPwrc1Spec> {
        StpdasW::new(self, 6)
    }
}
#[doc = "desc PWR_PWRC1\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrPwrc1Spec;
impl crate::RegisterSpec for PwrPwrc1Spec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`pwr_pwrc1::R`](R) reader structure"]
impl crate::Readable for PwrPwrc1Spec {}
#[doc = "`write(|w| ..)` method takes [`pwr_pwrc1::W`](W) writer structure"]
impl crate::Writable for PwrPwrc1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_PWRC1 to value 0"]
impl crate::Resettable for PwrPwrc1Spec {}
