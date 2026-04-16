#[doc = "Register `MMF_REMCR0` reader"]
pub type R = crate::R<MmfRemcr0Spec>;
#[doc = "Register `MMF_REMCR0` writer"]
pub type W = crate::W<MmfRemcr0Spec>;
#[doc = "Field `RM0SIZE` reader - desc RM0SIZE"]
pub type Rm0sizeR = crate::FieldReader;
#[doc = "Field `RM0SIZE` writer - desc RM0SIZE"]
pub type Rm0sizeW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `RM0TADDR` reader - desc RM0TADDR"]
pub type Rm0taddrR = crate::FieldReader<u32>;
#[doc = "Field `RM0TADDR` writer - desc RM0TADDR"]
pub type Rm0taddrW<'a, REG> = crate::FieldWriter<'a, REG, 17, u32>;
#[doc = "Field `EN0` reader - desc EN0"]
pub type En0R = crate::BitReader;
#[doc = "Field `EN0` writer - desc EN0"]
pub type En0W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - desc RM0SIZE"]
    #[inline(always)]
    pub fn rm0size(&self) -> Rm0sizeR {
        Rm0sizeR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 12:28 - desc RM0TADDR"]
    #[inline(always)]
    pub fn rm0taddr(&self) -> Rm0taddrR {
        Rm0taddrR::new((self.bits >> 12) & 0x0001_ffff)
    }
    #[doc = "Bit 31 - desc EN0"]
    #[inline(always)]
    pub fn en0(&self) -> En0R {
        En0R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - desc RM0SIZE"]
    #[inline(always)]
    pub fn rm0size(&mut self) -> Rm0sizeW<'_, MmfRemcr0Spec> {
        Rm0sizeW::new(self, 0)
    }
    #[doc = "Bits 12:28 - desc RM0TADDR"]
    #[inline(always)]
    pub fn rm0taddr(&mut self) -> Rm0taddrW<'_, MmfRemcr0Spec> {
        Rm0taddrW::new(self, 12)
    }
    #[doc = "Bit 31 - desc EN0"]
    #[inline(always)]
    pub fn en0(&mut self) -> En0W<'_, MmfRemcr0Spec> {
        En0W::new(self, 31)
    }
}
#[doc = "desc MMF_REMCR0\n\nYou can [`read`](crate::Reg::read) this register and get [`mmf_remcr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mmf_remcr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MmfRemcr0Spec;
impl crate::RegisterSpec for MmfRemcr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mmf_remcr0::R`](R) reader structure"]
impl crate::Readable for MmfRemcr0Spec {}
#[doc = "`write(|w| ..)` method takes [`mmf_remcr0::W`](W) writer structure"]
impl crate::Writable for MmfRemcr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MMF_REMCR0 to value 0"]
impl crate::Resettable for MmfRemcr0Spec {}
