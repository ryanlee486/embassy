#[doc = "Register `MCUCTL` reader"]
pub type R = crate::R<McuctlSpec>;
#[doc = "Register `MCUCTL` writer"]
pub type W = crate::W<McuctlSpec>;
#[doc = "Field `EDBGRQ` reader - desc EDBGRQ"]
pub type EdbgrqR = crate::BitReader;
#[doc = "Field `EDBGRQ` writer - desc EDBGRQ"]
pub type EdbgrqW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RESTART` reader - desc RESTART"]
pub type RestartR = crate::BitReader;
#[doc = "Field `RESTART` writer - desc RESTART"]
pub type RestartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DIRQ` reader - desc DIRQ"]
pub type DirqR = crate::BitReader;
#[doc = "Field `DIRQ` writer - desc DIRQ"]
pub type DirqW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc EDBGRQ"]
    #[inline(always)]
    pub fn edbgrq(&self) -> EdbgrqR {
        EdbgrqR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc RESTART"]
    #[inline(always)]
    pub fn restart(&self) -> RestartR {
        RestartR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 8 - desc DIRQ"]
    #[inline(always)]
    pub fn dirq(&self) -> DirqR {
        DirqR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc EDBGRQ"]
    #[inline(always)]
    pub fn edbgrq(&mut self) -> EdbgrqW<'_, McuctlSpec> {
        EdbgrqW::new(self, 0)
    }
    #[doc = "Bit 1 - desc RESTART"]
    #[inline(always)]
    pub fn restart(&mut self) -> RestartW<'_, McuctlSpec> {
        RestartW::new(self, 1)
    }
    #[doc = "Bit 8 - desc DIRQ"]
    #[inline(always)]
    pub fn dirq(&mut self) -> DirqW<'_, McuctlSpec> {
        DirqW::new(self, 8)
    }
}
#[doc = "desc MCUCTL\n\nYou can [`read`](crate::Reg::read) this register and get [`mcuctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcuctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McuctlSpec;
impl crate::RegisterSpec for McuctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcuctl::R`](R) reader structure"]
impl crate::Readable for McuctlSpec {}
#[doc = "`write(|w| ..)` method takes [`mcuctl::W`](W) writer structure"]
impl crate::Writable for McuctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCUCTL to value 0"]
impl crate::Resettable for McuctlSpec {}
