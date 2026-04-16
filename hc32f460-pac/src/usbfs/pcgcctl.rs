#[doc = "Register `PCGCCTL` reader"]
pub type R = crate::R<PcgcctlSpec>;
#[doc = "Register `PCGCCTL` writer"]
pub type W = crate::W<PcgcctlSpec>;
#[doc = "Field `STPPCLK` reader - desc STPPCLK"]
pub type StppclkR = crate::BitReader;
#[doc = "Field `STPPCLK` writer - desc STPPCLK"]
pub type StppclkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GATEHCLK` reader - desc GATEHCLK"]
pub type GatehclkR = crate::BitReader;
#[doc = "Field `GATEHCLK` writer - desc GATEHCLK"]
pub type GatehclkW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc STPPCLK"]
    #[inline(always)]
    pub fn stppclk(&self) -> StppclkR {
        StppclkR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc GATEHCLK"]
    #[inline(always)]
    pub fn gatehclk(&self) -> GatehclkR {
        GatehclkR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc STPPCLK"]
    #[inline(always)]
    pub fn stppclk(&mut self) -> StppclkW<'_, PcgcctlSpec> {
        StppclkW::new(self, 0)
    }
    #[doc = "Bit 1 - desc GATEHCLK"]
    #[inline(always)]
    pub fn gatehclk(&mut self) -> GatehclkW<'_, PcgcctlSpec> {
        GatehclkW::new(self, 1)
    }
}
#[doc = "desc PCGCCTL\n\nYou can [`read`](crate::Reg::read) this register and get [`pcgcctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pcgcctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PcgcctlSpec;
impl crate::RegisterSpec for PcgcctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pcgcctl::R`](R) reader structure"]
impl crate::Readable for PcgcctlSpec {}
#[doc = "`write(|w| ..)` method takes [`pcgcctl::W`](W) writer structure"]
impl crate::Writable for PcgcctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PCGCCTL to value 0"]
impl crate::Resettable for PcgcctlSpec {}
