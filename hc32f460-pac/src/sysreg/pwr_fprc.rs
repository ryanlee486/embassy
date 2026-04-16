#[doc = "Register `PWR_FPRC` reader"]
pub type R = crate::R<PwrFprcSpec>;
#[doc = "Register `PWR_FPRC` writer"]
pub type W = crate::W<PwrFprcSpec>;
#[doc = "Field `FPRCB0` reader - desc FPRCB0"]
pub type Fprcb0R = crate::BitReader;
#[doc = "Field `FPRCB0` writer - desc FPRCB0"]
pub type Fprcb0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FPRCB1` reader - desc FPRCB1"]
pub type Fprcb1R = crate::BitReader;
#[doc = "Field `FPRCB1` writer - desc FPRCB1"]
pub type Fprcb1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FPRCB2` reader - desc FPRCB2"]
pub type Fprcb2R = crate::BitReader;
#[doc = "Field `FPRCB2` writer - desc FPRCB2"]
pub type Fprcb2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FPRCB3` reader - desc FPRCB3"]
pub type Fprcb3R = crate::BitReader;
#[doc = "Field `FPRCB3` writer - desc FPRCB3"]
pub type Fprcb3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FPRCWE` reader - desc FPRCWE"]
pub type FprcweR = crate::FieldReader;
#[doc = "Field `FPRCWE` writer - desc FPRCWE"]
pub type FprcweW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bit 0 - desc FPRCB0"]
    #[inline(always)]
    pub fn fprcb0(&self) -> Fprcb0R {
        Fprcb0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc FPRCB1"]
    #[inline(always)]
    pub fn fprcb1(&self) -> Fprcb1R {
        Fprcb1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc FPRCB2"]
    #[inline(always)]
    pub fn fprcb2(&self) -> Fprcb2R {
        Fprcb2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc FPRCB3"]
    #[inline(always)]
    pub fn fprcb3(&self) -> Fprcb3R {
        Fprcb3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 8:15 - desc FPRCWE"]
    #[inline(always)]
    pub fn fprcwe(&self) -> FprcweR {
        FprcweR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - desc FPRCB0"]
    #[inline(always)]
    pub fn fprcb0(&mut self) -> Fprcb0W<'_, PwrFprcSpec> {
        Fprcb0W::new(self, 0)
    }
    #[doc = "Bit 1 - desc FPRCB1"]
    #[inline(always)]
    pub fn fprcb1(&mut self) -> Fprcb1W<'_, PwrFprcSpec> {
        Fprcb1W::new(self, 1)
    }
    #[doc = "Bit 2 - desc FPRCB2"]
    #[inline(always)]
    pub fn fprcb2(&mut self) -> Fprcb2W<'_, PwrFprcSpec> {
        Fprcb2W::new(self, 2)
    }
    #[doc = "Bit 3 - desc FPRCB3"]
    #[inline(always)]
    pub fn fprcb3(&mut self) -> Fprcb3W<'_, PwrFprcSpec> {
        Fprcb3W::new(self, 3)
    }
    #[doc = "Bits 8:15 - desc FPRCWE"]
    #[inline(always)]
    pub fn fprcwe(&mut self) -> FprcweW<'_, PwrFprcSpec> {
        FprcweW::new(self, 8)
    }
}
#[doc = "desc PWR_FPRC\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_fprc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_fprc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrFprcSpec;
impl crate::RegisterSpec for PwrFprcSpec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`pwr_fprc::R`](R) reader structure"]
impl crate::Readable for PwrFprcSpec {}
#[doc = "`write(|w| ..)` method takes [`pwr_fprc::W`](W) writer structure"]
impl crate::Writable for PwrFprcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWR_FPRC to value 0"]
impl crate::Resettable for PwrFprcSpec {}
