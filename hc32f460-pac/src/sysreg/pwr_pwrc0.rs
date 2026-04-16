#[doc = "Register `PWR_PWRC0` reader"]
pub type R = crate::R<PwrPwrc0Spec>;
#[doc = "Register `PWR_PWRC0` writer"]
pub type W = crate::W<PwrPwrc0Spec>;
#[doc = "Field `PDMDS` reader - desc PDMDS"]
pub type PdmdsR = crate::FieldReader;
#[doc = "Field `PDMDS` writer - desc PDMDS"]
pub type PdmdsW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `VVDRSD` reader - desc VVDRSD"]
pub type VvdrsdR = crate::BitReader;
#[doc = "Field `VVDRSD` writer - desc VVDRSD"]
pub type VvdrsdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RETRAMSD` reader - desc RETRAMSD"]
pub type RetramsdR = crate::BitReader;
#[doc = "Field `RETRAMSD` writer - desc RETRAMSD"]
pub type RetramsdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `IORTN` reader - desc IORTN"]
pub type IortnR = crate::FieldReader;
#[doc = "Field `IORTN` writer - desc IORTN"]
pub type IortnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PWDN` reader - desc PWDN"]
pub type PwdnR = crate::BitReader;
#[doc = "Field `PWDN` writer - desc PWDN"]
pub type PwdnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - desc PDMDS"]
    #[inline(always)]
    pub fn pdmds(&self) -> PdmdsR {
        PdmdsR::new(self.bits & 3)
    }
    #[doc = "Bit 2 - desc VVDRSD"]
    #[inline(always)]
    pub fn vvdrsd(&self) -> VvdrsdR {
        VvdrsdR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc RETRAMSD"]
    #[inline(always)]
    pub fn retramsd(&self) -> RetramsdR {
        RetramsdR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - desc IORTN"]
    #[inline(always)]
    pub fn iortn(&self) -> IortnR {
        IortnR::new((self.bits >> 4) & 3)
    }
    #[doc = "Bit 7 - desc PWDN"]
    #[inline(always)]
    pub fn pwdn(&self) -> PwdnR {
        PwdnR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - desc PDMDS"]
    #[inline(always)]
    pub fn pdmds(&mut self) -> PdmdsW<'_, PwrPwrc0Spec> {
        PdmdsW::new(self, 0)
    }
    #[doc = "Bit 2 - desc VVDRSD"]
    #[inline(always)]
    pub fn vvdrsd(&mut self) -> VvdrsdW<'_, PwrPwrc0Spec> {
        VvdrsdW::new(self, 2)
    }
    #[doc = "Bit 3 - desc RETRAMSD"]
    #[inline(always)]
    pub fn retramsd(&mut self) -> RetramsdW<'_, PwrPwrc0Spec> {
        RetramsdW::new(self, 3)
    }
    #[doc = "Bits 4:5 - desc IORTN"]
    #[inline(always)]
    pub fn iortn(&mut self) -> IortnW<'_, PwrPwrc0Spec> {
        IortnW::new(self, 4)
    }
    #[doc = "Bit 7 - desc PWDN"]
    #[inline(always)]
    pub fn pwdn(&mut self) -> PwdnW<'_, PwrPwrc0Spec> {
        PwdnW::new(self, 7)
    }
}
#[doc = "desc PWR_PWRC0\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_pwrc0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_pwrc0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrPwrc0Spec;
impl crate::RegisterSpec for PwrPwrc0Spec {
    type Ux = u8;
}
#[doc = "`read()` method returns [`pwr_pwrc0::R`](R) reader structure"]
impl crate::Readable for PwrPwrc0Spec {}
#[doc = "`write(|w| ..)` method takes [`pwr_pwrc0::W`](W) writer structure"]
impl crate::Writable for PwrPwrc0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_PWRC0 to value 0"]
impl crate::Resettable for PwrPwrc0Spec {}
