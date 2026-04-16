#[doc = "Register `MCUSTAT` reader"]
pub type R = crate::R<McustatSpec>;
#[doc = "Register `MCUSTAT` writer"]
pub type W = crate::W<McustatSpec>;
#[doc = "Field `AUTH` reader - desc AUTH"]
pub type AuthR = crate::BitReader;
#[doc = "Field `AUTH` writer - desc AUTH"]
pub type AuthW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `REMVLOCK` reader - desc REMVLOCK"]
pub type RemvlockR = crate::BitReader;
#[doc = "Field `REMVLOCK` writer - desc REMVLOCK"]
pub type RemvlockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAFTYLOCK1` reader - desc SAFTYLOCK1"]
pub type Saftylock1R = crate::BitReader;
#[doc = "Field `SAFTYLOCK1` writer - desc SAFTYLOCK1"]
pub type Saftylock1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAFTYLOCK2` reader - desc SAFTYLOCK2"]
pub type Saftylock2R = crate::BitReader;
#[doc = "Field `SAFTYLOCK2` writer - desc SAFTYLOCK2"]
pub type Saftylock2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPUSTOP` reader - desc CPUSTOP"]
pub type CpustopR = crate::BitReader;
#[doc = "Field `CPUSTOP` writer - desc CPUSTOP"]
pub type CpustopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPUSLEEP` reader - desc CPUSLEEP"]
pub type CpusleepR = crate::BitReader;
#[doc = "Field `CPUSLEEP` writer - desc CPUSLEEP"]
pub type CpusleepW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc AUTH"]
    #[inline(always)]
    pub fn auth(&self) -> AuthR {
        AuthR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc REMVLOCK"]
    #[inline(always)]
    pub fn remvlock(&self) -> RemvlockR {
        RemvlockR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc SAFTYLOCK1"]
    #[inline(always)]
    pub fn saftylock1(&self) -> Saftylock1R {
        Saftylock1R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc SAFTYLOCK2"]
    #[inline(always)]
    pub fn saftylock2(&self) -> Saftylock2R {
        Saftylock2R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 8 - desc CPUSTOP"]
    #[inline(always)]
    pub fn cpustop(&self) -> CpustopR {
        CpustopR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - desc CPUSLEEP"]
    #[inline(always)]
    pub fn cpusleep(&self) -> CpusleepR {
        CpusleepR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc AUTH"]
    #[inline(always)]
    pub fn auth(&mut self) -> AuthW<'_, McustatSpec> {
        AuthW::new(self, 0)
    }
    #[doc = "Bit 1 - desc REMVLOCK"]
    #[inline(always)]
    pub fn remvlock(&mut self) -> RemvlockW<'_, McustatSpec> {
        RemvlockW::new(self, 1)
    }
    #[doc = "Bit 2 - desc SAFTYLOCK1"]
    #[inline(always)]
    pub fn saftylock1(&mut self) -> Saftylock1W<'_, McustatSpec> {
        Saftylock1W::new(self, 2)
    }
    #[doc = "Bit 3 - desc SAFTYLOCK2"]
    #[inline(always)]
    pub fn saftylock2(&mut self) -> Saftylock2W<'_, McustatSpec> {
        Saftylock2W::new(self, 3)
    }
    #[doc = "Bit 8 - desc CPUSTOP"]
    #[inline(always)]
    pub fn cpustop(&mut self) -> CpustopW<'_, McustatSpec> {
        CpustopW::new(self, 8)
    }
    #[doc = "Bit 9 - desc CPUSLEEP"]
    #[inline(always)]
    pub fn cpusleep(&mut self) -> CpusleepW<'_, McustatSpec> {
        CpusleepW::new(self, 9)
    }
}
#[doc = "desc MCUSTAT\n\nYou can [`read`](crate::Reg::read) this register and get [`mcustat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcustat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McustatSpec;
impl crate::RegisterSpec for McustatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcustat::R`](R) reader structure"]
impl crate::Readable for McustatSpec {}
#[doc = "`write(|w| ..)` method takes [`mcustat::W`](W) writer structure"]
impl crate::Writable for McustatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCUSTAT to value 0"]
impl crate::Resettable for McustatSpec {}
