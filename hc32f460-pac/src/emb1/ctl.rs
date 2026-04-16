#[doc = "Register `CTL` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `CTL` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `PORTINEN` reader - desc PORTINEN"]
pub type PortinenR = crate::BitReader;
#[doc = "Field `PORTINEN` writer - desc PORTINEN"]
pub type PortinenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CMPEN` reader - desc CMPEN"]
pub type CmpenR = crate::FieldReader;
#[doc = "Field `CMPEN` writer - desc CMPEN"]
pub type CmpenW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `OSCSTPEN` reader - desc OSCSTPEN"]
pub type OscstpenR = crate::BitReader;
#[doc = "Field `OSCSTPEN` writer - desc OSCSTPEN"]
pub type OscstpenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWMSEN` reader - desc PWMSEN"]
pub type PwmsenR = crate::FieldReader;
#[doc = "Field `PWMSEN` writer - desc PWMSEN"]
pub type PwmsenW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `NFSEL` reader - desc NFSEL"]
pub type NfselR = crate::FieldReader;
#[doc = "Field `NFSEL` writer - desc NFSEL"]
pub type NfselW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `NFEN` reader - desc NFEN"]
pub type NfenR = crate::BitReader;
#[doc = "Field `NFEN` writer - desc NFEN"]
pub type NfenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INVSEL` reader - desc INVSEL"]
pub type InvselR = crate::BitReader;
#[doc = "Field `INVSEL` writer - desc INVSEL"]
pub type InvselW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc PORTINEN"]
    #[inline(always)]
    pub fn portinen(&self) -> PortinenR {
        PortinenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - desc CMPEN"]
    #[inline(always)]
    pub fn cmpen(&self) -> CmpenR {
        CmpenR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 5 - desc OSCSTPEN"]
    #[inline(always)]
    pub fn oscstpen(&self) -> OscstpenR {
        OscstpenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:8 - desc PWMSEN"]
    #[inline(always)]
    pub fn pwmsen(&self) -> PwmsenR {
        PwmsenR::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 28:29 - desc NFSEL"]
    #[inline(always)]
    pub fn nfsel(&self) -> NfselR {
        NfselR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - desc NFEN"]
    #[inline(always)]
    pub fn nfen(&self) -> NfenR {
        NfenR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - desc INVSEL"]
    #[inline(always)]
    pub fn invsel(&self) -> InvselR {
        InvselR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc PORTINEN"]
    #[inline(always)]
    pub fn portinen(&mut self) -> PortinenW<'_, CtlSpec> {
        PortinenW::new(self, 0)
    }
    #[doc = "Bits 1:3 - desc CMPEN"]
    #[inline(always)]
    pub fn cmpen(&mut self) -> CmpenW<'_, CtlSpec> {
        CmpenW::new(self, 1)
    }
    #[doc = "Bit 5 - desc OSCSTPEN"]
    #[inline(always)]
    pub fn oscstpen(&mut self) -> OscstpenW<'_, CtlSpec> {
        OscstpenW::new(self, 5)
    }
    #[doc = "Bits 6:8 - desc PWMSEN"]
    #[inline(always)]
    pub fn pwmsen(&mut self) -> PwmsenW<'_, CtlSpec> {
        PwmsenW::new(self, 6)
    }
    #[doc = "Bits 28:29 - desc NFSEL"]
    #[inline(always)]
    pub fn nfsel(&mut self) -> NfselW<'_, CtlSpec> {
        NfselW::new(self, 28)
    }
    #[doc = "Bit 30 - desc NFEN"]
    #[inline(always)]
    pub fn nfen(&mut self) -> NfenW<'_, CtlSpec> {
        NfenW::new(self, 30)
    }
    #[doc = "Bit 31 - desc INVSEL"]
    #[inline(always)]
    pub fn invsel(&mut self) -> InvselW<'_, CtlSpec> {
        InvselW::new(self, 31)
    }
}
#[doc = "desc CTL\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CTL to value 0"]
impl crate::Resettable for CtlSpec {}
