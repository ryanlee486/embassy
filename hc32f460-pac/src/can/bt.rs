#[doc = "Register `BT` reader"]
pub type R = crate::R<BtSpec>;
#[doc = "Register `BT` writer"]
pub type W = crate::W<BtSpec>;
#[doc = "Field `SEG_1` reader - desc SEG_1"]
pub type Seg1R = crate::FieldReader;
#[doc = "Field `SEG_1` writer - desc SEG_1"]
pub type Seg1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SEG_2` reader - desc SEG_2"]
pub type Seg2R = crate::FieldReader;
#[doc = "Field `SEG_2` writer - desc SEG_2"]
pub type Seg2W<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `SJW` reader - desc SJW"]
pub type SjwR = crate::FieldReader;
#[doc = "Field `SJW` writer - desc SJW"]
pub type SjwW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `PRESC` reader - desc PRESC"]
pub type PrescR = crate::FieldReader;
#[doc = "Field `PRESC` writer - desc PRESC"]
pub type PrescW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - desc SEG_1"]
    #[inline(always)]
    pub fn seg_1(&self) -> Seg1R {
        Seg1R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:14 - desc SEG_2"]
    #[inline(always)]
    pub fn seg_2(&self) -> Seg2R {
        Seg2R::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bits 16:22 - desc SJW"]
    #[inline(always)]
    pub fn sjw(&self) -> SjwR {
        SjwR::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bits 24:31 - desc PRESC"]
    #[inline(always)]
    pub fn presc(&self) -> PrescR {
        PrescR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - desc SEG_1"]
    #[inline(always)]
    pub fn seg_1(&mut self) -> Seg1W<'_, BtSpec> {
        Seg1W::new(self, 0)
    }
    #[doc = "Bits 8:14 - desc SEG_2"]
    #[inline(always)]
    pub fn seg_2(&mut self) -> Seg2W<'_, BtSpec> {
        Seg2W::new(self, 8)
    }
    #[doc = "Bits 16:22 - desc SJW"]
    #[inline(always)]
    pub fn sjw(&mut self) -> SjwW<'_, BtSpec> {
        SjwW::new(self, 16)
    }
    #[doc = "Bits 24:31 - desc PRESC"]
    #[inline(always)]
    pub fn presc(&mut self) -> PrescW<'_, BtSpec> {
        PrescW::new(self, 24)
    }
}
#[doc = "desc BT\n\nYou can [`read`](crate::Reg::read) this register and get [`bt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BtSpec;
impl crate::RegisterSpec for BtSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt::R`](R) reader structure"]
impl crate::Readable for BtSpec {}
#[doc = "`write(|w| ..)` method takes [`bt::W`](W) writer structure"]
impl crate::Writable for BtSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT to value 0x0102_0203"]
impl crate::Resettable for BtSpec {
    const RESET_VALUE: u32 = 0x0102_0203;
}
