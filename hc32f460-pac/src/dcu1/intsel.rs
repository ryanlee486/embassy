#[doc = "Register `INTSEL` reader"]
pub type R = crate::R<IntselSpec>;
#[doc = "Register `INTSEL` writer"]
pub type W = crate::W<IntselSpec>;
#[doc = "Field `INT_OP` reader - desc INT_OP"]
pub type IntOpR = crate::BitReader;
#[doc = "Field `INT_OP` writer - desc INT_OP"]
pub type IntOpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INT_LS2` reader - desc INT_LS2"]
pub type IntLs2R = crate::BitReader;
#[doc = "Field `INT_LS2` writer - desc INT_LS2"]
pub type IntLs2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INT_EQ2` reader - desc INT_EQ2"]
pub type IntEq2R = crate::BitReader;
#[doc = "Field `INT_EQ2` writer - desc INT_EQ2"]
pub type IntEq2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INT_GT2` reader - desc INT_GT2"]
pub type IntGt2R = crate::BitReader;
#[doc = "Field `INT_GT2` writer - desc INT_GT2"]
pub type IntGt2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INT_LS1` reader - desc INT_LS1"]
pub type IntLs1R = crate::BitReader;
#[doc = "Field `INT_LS1` writer - desc INT_LS1"]
pub type IntLs1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INT_EQ1` reader - desc INT_EQ1"]
pub type IntEq1R = crate::BitReader;
#[doc = "Field `INT_EQ1` writer - desc INT_EQ1"]
pub type IntEq1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INT_GT1` reader - desc INT_GT1"]
pub type IntGt1R = crate::BitReader;
#[doc = "Field `INT_GT1` writer - desc INT_GT1"]
pub type IntGt1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INT_WIN` reader - desc INT_WIN"]
pub type IntWinR = crate::FieldReader;
#[doc = "Field `INT_WIN` writer - desc INT_WIN"]
pub type IntWinW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0 - desc INT_OP"]
    #[inline(always)]
    pub fn int_op(&self) -> IntOpR {
        IntOpR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc INT_LS2"]
    #[inline(always)]
    pub fn int_ls2(&self) -> IntLs2R {
        IntLs2R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc INT_EQ2"]
    #[inline(always)]
    pub fn int_eq2(&self) -> IntEq2R {
        IntEq2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc INT_GT2"]
    #[inline(always)]
    pub fn int_gt2(&self) -> IntGt2R {
        IntGt2R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - desc INT_LS1"]
    #[inline(always)]
    pub fn int_ls1(&self) -> IntLs1R {
        IntLs1R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - desc INT_EQ1"]
    #[inline(always)]
    pub fn int_eq1(&self) -> IntEq1R {
        IntEq1R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - desc INT_GT1"]
    #[inline(always)]
    pub fn int_gt1(&self) -> IntGt1R {
        IntGt1R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:8 - desc INT_WIN"]
    #[inline(always)]
    pub fn int_win(&self) -> IntWinR {
        IntWinR::new(((self.bits >> 7) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - desc INT_OP"]
    #[inline(always)]
    pub fn int_op(&mut self) -> IntOpW<'_, IntselSpec> {
        IntOpW::new(self, 0)
    }
    #[doc = "Bit 1 - desc INT_LS2"]
    #[inline(always)]
    pub fn int_ls2(&mut self) -> IntLs2W<'_, IntselSpec> {
        IntLs2W::new(self, 1)
    }
    #[doc = "Bit 2 - desc INT_EQ2"]
    #[inline(always)]
    pub fn int_eq2(&mut self) -> IntEq2W<'_, IntselSpec> {
        IntEq2W::new(self, 2)
    }
    #[doc = "Bit 3 - desc INT_GT2"]
    #[inline(always)]
    pub fn int_gt2(&mut self) -> IntGt2W<'_, IntselSpec> {
        IntGt2W::new(self, 3)
    }
    #[doc = "Bit 4 - desc INT_LS1"]
    #[inline(always)]
    pub fn int_ls1(&mut self) -> IntLs1W<'_, IntselSpec> {
        IntLs1W::new(self, 4)
    }
    #[doc = "Bit 5 - desc INT_EQ1"]
    #[inline(always)]
    pub fn int_eq1(&mut self) -> IntEq1W<'_, IntselSpec> {
        IntEq1W::new(self, 5)
    }
    #[doc = "Bit 6 - desc INT_GT1"]
    #[inline(always)]
    pub fn int_gt1(&mut self) -> IntGt1W<'_, IntselSpec> {
        IntGt1W::new(self, 6)
    }
    #[doc = "Bits 7:8 - desc INT_WIN"]
    #[inline(always)]
    pub fn int_win(&mut self) -> IntWinW<'_, IntselSpec> {
        IntWinW::new(self, 7)
    }
}
#[doc = "desc INTSEL\n\nYou can [`read`](crate::Reg::read) this register and get [`intsel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intsel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntselSpec;
impl crate::RegisterSpec for IntselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intsel::R`](R) reader structure"]
impl crate::Readable for IntselSpec {}
#[doc = "`write(|w| ..)` method takes [`intsel::W`](W) writer structure"]
impl crate::Writable for IntselSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INTSEL to value 0"]
impl crate::Resettable for IntselSpec {}
