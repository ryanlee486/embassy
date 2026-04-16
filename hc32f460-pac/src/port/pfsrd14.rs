#[doc = "Register `PFSRD14` reader"]
pub type R = crate::R<Pfsrd14Spec>;
#[doc = "Register `PFSRD14` writer"]
pub type W = crate::W<Pfsrd14Spec>;
#[doc = "Field `FSEL` reader - desc FSEL"]
pub type FselR = crate::FieldReader;
#[doc = "Field `FSEL` writer - desc FSEL"]
pub type FselW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `BFE` reader - desc BFE"]
pub type BfeR = crate::BitReader;
#[doc = "Field `BFE` writer - desc BFE"]
pub type BfeW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:5 - desc FSEL"]
    #[inline(always)]
    pub fn fsel(&self) -> FselR {
        FselR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 8 - desc BFE"]
    #[inline(always)]
    pub fn bfe(&self) -> BfeR {
        BfeR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - desc FSEL"]
    #[inline(always)]
    pub fn fsel(&mut self) -> FselW<'_, Pfsrd14Spec> {
        FselW::new(self, 0)
    }
    #[doc = "Bit 8 - desc BFE"]
    #[inline(always)]
    pub fn bfe(&mut self) -> BfeW<'_, Pfsrd14Spec> {
        BfeW::new(self, 8)
    }
}
#[doc = "desc PFSRD14\n\nYou can [`read`](crate::Reg::read) this register and get [`pfsrd14::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pfsrd14::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pfsrd14Spec;
impl crate::RegisterSpec for Pfsrd14Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`pfsrd14::R`](R) reader structure"]
impl crate::Readable for Pfsrd14Spec {}
#[doc = "`write(|w| ..)` method takes [`pfsrd14::W`](W) writer structure"]
impl crate::Writable for Pfsrd14Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PFSRD14 to value 0"]
impl crate::Resettable for Pfsrd14Spec {}
