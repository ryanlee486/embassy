#[doc = "Register `BCSTR` reader"]
pub type R = crate::R<BcstrSpec>;
#[doc = "Register `BCSTR` writer"]
pub type W = crate::W<BcstrSpec>;
#[doc = "Field `START` reader - desc START"]
pub type StartR = crate::BitReader;
#[doc = "Field `START` writer - desc START"]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DIR` reader - desc DIR"]
pub type DirR = crate::BitReader;
#[doc = "Field `DIR` writer - desc DIR"]
pub type DirW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MODE` reader - desc MODE"]
pub type ModeR = crate::BitReader;
#[doc = "Field `MODE` writer - desc MODE"]
pub type ModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SYNST` reader - desc SYNST"]
pub type SynstR = crate::BitReader;
#[doc = "Field `SYNST` writer - desc SYNST"]
pub type SynstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CKDIV` reader - desc CKDIV"]
pub type CkdivR = crate::FieldReader;
#[doc = "Field `CKDIV` writer - desc CKDIV"]
pub type CkdivW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `ITENOVF` reader - desc ITENOVF"]
pub type ItenovfR = crate::BitReader;
#[doc = "Field `ITENOVF` writer - desc ITENOVF"]
pub type ItenovfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ITENUDF` reader - desc ITENUDF"]
pub type ItenudfR = crate::BitReader;
#[doc = "Field `ITENUDF` writer - desc ITENUDF"]
pub type ItenudfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVFF` reader - desc OVFF"]
pub type OvffR = crate::BitReader;
#[doc = "Field `OVFF` writer - desc OVFF"]
pub type OvffW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UDFF` reader - desc UDFF"]
pub type UdffR = crate::BitReader;
#[doc = "Field `UDFF` writer - desc UDFF"]
pub type UdffW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc START"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc DIR"]
    #[inline(always)]
    pub fn dir(&self) -> DirR {
        DirR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc MODE"]
    #[inline(always)]
    pub fn mode(&self) -> ModeR {
        ModeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc SYNST"]
    #[inline(always)]
    pub fn synst(&self) -> SynstR {
        SynstR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - desc CKDIV"]
    #[inline(always)]
    pub fn ckdiv(&self) -> CkdivR {
        CkdivR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 12 - desc ITENOVF"]
    #[inline(always)]
    pub fn itenovf(&self) -> ItenovfR {
        ItenovfR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - desc ITENUDF"]
    #[inline(always)]
    pub fn itenudf(&self) -> ItenudfR {
        ItenudfR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - desc OVFF"]
    #[inline(always)]
    pub fn ovff(&self) -> OvffR {
        OvffR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - desc UDFF"]
    #[inline(always)]
    pub fn udff(&self) -> UdffR {
        UdffR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc START"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, BcstrSpec> {
        StartW::new(self, 0)
    }
    #[doc = "Bit 1 - desc DIR"]
    #[inline(always)]
    pub fn dir(&mut self) -> DirW<'_, BcstrSpec> {
        DirW::new(self, 1)
    }
    #[doc = "Bit 2 - desc MODE"]
    #[inline(always)]
    pub fn mode(&mut self) -> ModeW<'_, BcstrSpec> {
        ModeW::new(self, 2)
    }
    #[doc = "Bit 3 - desc SYNST"]
    #[inline(always)]
    pub fn synst(&mut self) -> SynstW<'_, BcstrSpec> {
        SynstW::new(self, 3)
    }
    #[doc = "Bits 4:7 - desc CKDIV"]
    #[inline(always)]
    pub fn ckdiv(&mut self) -> CkdivW<'_, BcstrSpec> {
        CkdivW::new(self, 4)
    }
    #[doc = "Bit 12 - desc ITENOVF"]
    #[inline(always)]
    pub fn itenovf(&mut self) -> ItenovfW<'_, BcstrSpec> {
        ItenovfW::new(self, 12)
    }
    #[doc = "Bit 13 - desc ITENUDF"]
    #[inline(always)]
    pub fn itenudf(&mut self) -> ItenudfW<'_, BcstrSpec> {
        ItenudfW::new(self, 13)
    }
    #[doc = "Bit 14 - desc OVFF"]
    #[inline(always)]
    pub fn ovff(&mut self) -> OvffW<'_, BcstrSpec> {
        OvffW::new(self, 14)
    }
    #[doc = "Bit 15 - desc UDFF"]
    #[inline(always)]
    pub fn udff(&mut self) -> UdffW<'_, BcstrSpec> {
        UdffW::new(self, 15)
    }
}
#[doc = "desc BCSTR\n\nYou can [`read`](crate::Reg::read) this register and get [`bcstr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bcstr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BcstrSpec;
impl crate::RegisterSpec for BcstrSpec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`bcstr::R`](R) reader structure"]
impl crate::Readable for BcstrSpec {}
#[doc = "`write(|w| ..)` method takes [`bcstr::W`](W) writer structure"]
impl crate::Writable for BcstrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BCSTR to value 0x02"]
impl crate::Resettable for BcstrSpec {
    const RESET_VALUE: u16 = 0x02;
}
