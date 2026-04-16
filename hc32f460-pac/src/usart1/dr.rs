#[doc = "Register `DR` reader"]
pub type R = crate::R<DrSpec>;
#[doc = "Register `DR` writer"]
pub type W = crate::W<DrSpec>;
#[doc = "Field `TDR` reader - desc TDR"]
pub type TdrR = crate::FieldReader<u16>;
#[doc = "Field `TDR` writer - desc TDR"]
pub type TdrW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `MPID` reader - desc MPID"]
pub type MpidR = crate::BitReader;
#[doc = "Field `MPID` writer - desc MPID"]
pub type MpidW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RDR` reader - desc RDR"]
pub type RdrR = crate::FieldReader<u16>;
#[doc = "Field `RDR` writer - desc RDR"]
pub type RdrW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
impl R {
    #[doc = "Bits 0:8 - desc TDR"]
    #[inline(always)]
    pub fn tdr(&self) -> TdrR {
        TdrR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - desc MPID"]
    #[inline(always)]
    pub fn mpid(&self) -> MpidR {
        MpidR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 16:24 - desc RDR"]
    #[inline(always)]
    pub fn rdr(&self) -> RdrR {
        RdrR::new(((self.bits >> 16) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - desc TDR"]
    #[inline(always)]
    pub fn tdr(&mut self) -> TdrW<'_, DrSpec> {
        TdrW::new(self, 0)
    }
    #[doc = "Bit 9 - desc MPID"]
    #[inline(always)]
    pub fn mpid(&mut self) -> MpidW<'_, DrSpec> {
        MpidW::new(self, 9)
    }
    #[doc = "Bits 16:24 - desc RDR"]
    #[inline(always)]
    pub fn rdr(&mut self) -> RdrW<'_, DrSpec> {
        RdrW::new(self, 16)
    }
}
#[doc = "desc DR\n\nYou can [`read`](crate::Reg::read) this register and get [`dr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DrSpec;
impl crate::RegisterSpec for DrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dr::R`](R) reader structure"]
impl crate::Readable for DrSpec {}
#[doc = "`write(|w| ..)` method takes [`dr::W`](W) writer structure"]
impl crate::Writable for DrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DR to value 0x01ff"]
impl crate::Resettable for DrSpec {
    const RESET_VALUE: u32 = 0x01ff;
}
