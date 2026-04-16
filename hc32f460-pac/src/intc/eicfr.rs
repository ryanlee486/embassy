#[doc = "Register `EICFR` reader"]
pub type R = crate::R<EicfrSpec>;
#[doc = "Register `EICFR` writer"]
pub type W = crate::W<EicfrSpec>;
#[doc = "Field `EICFR0` reader - desc EICFR0"]
pub type Eicfr0R = crate::BitReader;
#[doc = "Field `EICFR0` writer - desc EICFR0"]
pub type Eicfr0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR1` reader - desc EICFR1"]
pub type Eicfr1R = crate::BitReader;
#[doc = "Field `EICFR1` writer - desc EICFR1"]
pub type Eicfr1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR2` reader - desc EICFR2"]
pub type Eicfr2R = crate::BitReader;
#[doc = "Field `EICFR2` writer - desc EICFR2"]
pub type Eicfr2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR3` reader - desc EICFR3"]
pub type Eicfr3R = crate::BitReader;
#[doc = "Field `EICFR3` writer - desc EICFR3"]
pub type Eicfr3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR4` reader - desc EICFR4"]
pub type Eicfr4R = crate::BitReader;
#[doc = "Field `EICFR4` writer - desc EICFR4"]
pub type Eicfr4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR5` reader - desc EICFR5"]
pub type Eicfr5R = crate::BitReader;
#[doc = "Field `EICFR5` writer - desc EICFR5"]
pub type Eicfr5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR6` reader - desc EICFR6"]
pub type Eicfr6R = crate::BitReader;
#[doc = "Field `EICFR6` writer - desc EICFR6"]
pub type Eicfr6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR7` reader - desc EICFR7"]
pub type Eicfr7R = crate::BitReader;
#[doc = "Field `EICFR7` writer - desc EICFR7"]
pub type Eicfr7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR8` reader - desc EICFR8"]
pub type Eicfr8R = crate::BitReader;
#[doc = "Field `EICFR8` writer - desc EICFR8"]
pub type Eicfr8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR9` reader - desc EICFR9"]
pub type Eicfr9R = crate::BitReader;
#[doc = "Field `EICFR9` writer - desc EICFR9"]
pub type Eicfr9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR10` reader - desc EICFR10"]
pub type Eicfr10R = crate::BitReader;
#[doc = "Field `EICFR10` writer - desc EICFR10"]
pub type Eicfr10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR11` reader - desc EICFR11"]
pub type Eicfr11R = crate::BitReader;
#[doc = "Field `EICFR11` writer - desc EICFR11"]
pub type Eicfr11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR12` reader - desc EICFR12"]
pub type Eicfr12R = crate::BitReader;
#[doc = "Field `EICFR12` writer - desc EICFR12"]
pub type Eicfr12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR13` reader - desc EICFR13"]
pub type Eicfr13R = crate::BitReader;
#[doc = "Field `EICFR13` writer - desc EICFR13"]
pub type Eicfr13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR14` reader - desc EICFR14"]
pub type Eicfr14R = crate::BitReader;
#[doc = "Field `EICFR14` writer - desc EICFR14"]
pub type Eicfr14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EICFR15` reader - desc EICFR15"]
pub type Eicfr15R = crate::BitReader;
#[doc = "Field `EICFR15` writer - desc EICFR15"]
pub type Eicfr15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc EICFR0"]
    #[inline(always)]
    pub fn eicfr0(&self) -> Eicfr0R {
        Eicfr0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc EICFR1"]
    #[inline(always)]
    pub fn eicfr1(&self) -> Eicfr1R {
        Eicfr1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc EICFR2"]
    #[inline(always)]
    pub fn eicfr2(&self) -> Eicfr2R {
        Eicfr2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc EICFR3"]
    #[inline(always)]
    pub fn eicfr3(&self) -> Eicfr3R {
        Eicfr3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - desc EICFR4"]
    #[inline(always)]
    pub fn eicfr4(&self) -> Eicfr4R {
        Eicfr4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - desc EICFR5"]
    #[inline(always)]
    pub fn eicfr5(&self) -> Eicfr5R {
        Eicfr5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - desc EICFR6"]
    #[inline(always)]
    pub fn eicfr6(&self) -> Eicfr6R {
        Eicfr6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - desc EICFR7"]
    #[inline(always)]
    pub fn eicfr7(&self) -> Eicfr7R {
        Eicfr7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - desc EICFR8"]
    #[inline(always)]
    pub fn eicfr8(&self) -> Eicfr8R {
        Eicfr8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - desc EICFR9"]
    #[inline(always)]
    pub fn eicfr9(&self) -> Eicfr9R {
        Eicfr9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - desc EICFR10"]
    #[inline(always)]
    pub fn eicfr10(&self) -> Eicfr10R {
        Eicfr10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - desc EICFR11"]
    #[inline(always)]
    pub fn eicfr11(&self) -> Eicfr11R {
        Eicfr11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - desc EICFR12"]
    #[inline(always)]
    pub fn eicfr12(&self) -> Eicfr12R {
        Eicfr12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - desc EICFR13"]
    #[inline(always)]
    pub fn eicfr13(&self) -> Eicfr13R {
        Eicfr13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - desc EICFR14"]
    #[inline(always)]
    pub fn eicfr14(&self) -> Eicfr14R {
        Eicfr14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - desc EICFR15"]
    #[inline(always)]
    pub fn eicfr15(&self) -> Eicfr15R {
        Eicfr15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc EICFR0"]
    #[inline(always)]
    pub fn eicfr0(&mut self) -> Eicfr0W<'_, EicfrSpec> {
        Eicfr0W::new(self, 0)
    }
    #[doc = "Bit 1 - desc EICFR1"]
    #[inline(always)]
    pub fn eicfr1(&mut self) -> Eicfr1W<'_, EicfrSpec> {
        Eicfr1W::new(self, 1)
    }
    #[doc = "Bit 2 - desc EICFR2"]
    #[inline(always)]
    pub fn eicfr2(&mut self) -> Eicfr2W<'_, EicfrSpec> {
        Eicfr2W::new(self, 2)
    }
    #[doc = "Bit 3 - desc EICFR3"]
    #[inline(always)]
    pub fn eicfr3(&mut self) -> Eicfr3W<'_, EicfrSpec> {
        Eicfr3W::new(self, 3)
    }
    #[doc = "Bit 4 - desc EICFR4"]
    #[inline(always)]
    pub fn eicfr4(&mut self) -> Eicfr4W<'_, EicfrSpec> {
        Eicfr4W::new(self, 4)
    }
    #[doc = "Bit 5 - desc EICFR5"]
    #[inline(always)]
    pub fn eicfr5(&mut self) -> Eicfr5W<'_, EicfrSpec> {
        Eicfr5W::new(self, 5)
    }
    #[doc = "Bit 6 - desc EICFR6"]
    #[inline(always)]
    pub fn eicfr6(&mut self) -> Eicfr6W<'_, EicfrSpec> {
        Eicfr6W::new(self, 6)
    }
    #[doc = "Bit 7 - desc EICFR7"]
    #[inline(always)]
    pub fn eicfr7(&mut self) -> Eicfr7W<'_, EicfrSpec> {
        Eicfr7W::new(self, 7)
    }
    #[doc = "Bit 8 - desc EICFR8"]
    #[inline(always)]
    pub fn eicfr8(&mut self) -> Eicfr8W<'_, EicfrSpec> {
        Eicfr8W::new(self, 8)
    }
    #[doc = "Bit 9 - desc EICFR9"]
    #[inline(always)]
    pub fn eicfr9(&mut self) -> Eicfr9W<'_, EicfrSpec> {
        Eicfr9W::new(self, 9)
    }
    #[doc = "Bit 10 - desc EICFR10"]
    #[inline(always)]
    pub fn eicfr10(&mut self) -> Eicfr10W<'_, EicfrSpec> {
        Eicfr10W::new(self, 10)
    }
    #[doc = "Bit 11 - desc EICFR11"]
    #[inline(always)]
    pub fn eicfr11(&mut self) -> Eicfr11W<'_, EicfrSpec> {
        Eicfr11W::new(self, 11)
    }
    #[doc = "Bit 12 - desc EICFR12"]
    #[inline(always)]
    pub fn eicfr12(&mut self) -> Eicfr12W<'_, EicfrSpec> {
        Eicfr12W::new(self, 12)
    }
    #[doc = "Bit 13 - desc EICFR13"]
    #[inline(always)]
    pub fn eicfr13(&mut self) -> Eicfr13W<'_, EicfrSpec> {
        Eicfr13W::new(self, 13)
    }
    #[doc = "Bit 14 - desc EICFR14"]
    #[inline(always)]
    pub fn eicfr14(&mut self) -> Eicfr14W<'_, EicfrSpec> {
        Eicfr14W::new(self, 14)
    }
    #[doc = "Bit 15 - desc EICFR15"]
    #[inline(always)]
    pub fn eicfr15(&mut self) -> Eicfr15W<'_, EicfrSpec> {
        Eicfr15W::new(self, 15)
    }
}
#[doc = "desc EICFR\n\nYou can [`read`](crate::Reg::read) this register and get [`eicfr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`eicfr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EicfrSpec;
impl crate::RegisterSpec for EicfrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`eicfr::R`](R) reader structure"]
impl crate::Readable for EicfrSpec {}
#[doc = "`write(|w| ..)` method takes [`eicfr::W`](W) writer structure"]
impl crate::Writable for EicfrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EICFR to value 0"]
impl crate::Resettable for EicfrSpec {}
