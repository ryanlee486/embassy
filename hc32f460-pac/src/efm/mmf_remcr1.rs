#[doc = "Register `MMF_REMCR1` reader"]
pub type R = crate::R<MmfRemcr1Spec>;
#[doc = "Register `MMF_REMCR1` writer"]
pub type W = crate::W<MmfRemcr1Spec>;
#[doc = "Field `RM1SIZE` reader - desc RM1SIZE"]
pub type Rm1sizeR = crate::FieldReader;
#[doc = "Field `RM1SIZE` writer - desc RM1SIZE"]
pub type Rm1sizeW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `RM1TADDR` reader - desc RM1TADDR"]
pub type Rm1taddrR = crate::FieldReader<u32>;
#[doc = "Field `RM1TADDR` writer - desc RM1TADDR"]
pub type Rm1taddrW<'a, REG> = crate::FieldWriter<'a, REG, 17, u32>;
#[doc = "Field `EN1` reader - desc EN1"]
pub type En1R = crate::BitReader;
#[doc = "Field `EN1` writer - desc EN1"]
pub type En1W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - desc RM1SIZE"]
    #[inline(always)]
    pub fn rm1size(&self) -> Rm1sizeR {
        Rm1sizeR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 12:28 - desc RM1TADDR"]
    #[inline(always)]
    pub fn rm1taddr(&self) -> Rm1taddrR {
        Rm1taddrR::new((self.bits >> 12) & 0x0001_ffff)
    }
    #[doc = "Bit 31 - desc EN1"]
    #[inline(always)]
    pub fn en1(&self) -> En1R {
        En1R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - desc RM1SIZE"]
    #[inline(always)]
    pub fn rm1size(&mut self) -> Rm1sizeW<'_, MmfRemcr1Spec> {
        Rm1sizeW::new(self, 0)
    }
    #[doc = "Bits 12:28 - desc RM1TADDR"]
    #[inline(always)]
    pub fn rm1taddr(&mut self) -> Rm1taddrW<'_, MmfRemcr1Spec> {
        Rm1taddrW::new(self, 12)
    }
    #[doc = "Bit 31 - desc EN1"]
    #[inline(always)]
    pub fn en1(&mut self) -> En1W<'_, MmfRemcr1Spec> {
        En1W::new(self, 31)
    }
}
#[doc = "desc MMF_REMCR1\n\nYou can [`read`](crate::Reg::read) this register and get [`mmf_remcr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mmf_remcr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MmfRemcr1Spec;
impl crate::RegisterSpec for MmfRemcr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mmf_remcr1::R`](R) reader structure"]
impl crate::Readable for MmfRemcr1Spec {}
#[doc = "`write(|w| ..)` method takes [`mmf_remcr1::W`](W) writer structure"]
impl crate::Writable for MmfRemcr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MMF_REMCR1 to value 0"]
impl crate::Resettable for MmfRemcr1Spec {}
