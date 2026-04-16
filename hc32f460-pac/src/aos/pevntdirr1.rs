#[doc = "Register `PEVNTDIRR1` reader"]
pub type R = crate::R<Pevntdirr1Spec>;
#[doc = "Register `PEVNTDIRR1` writer"]
pub type W = crate::W<Pevntdirr1Spec>;
#[doc = "Field `PDIR00` reader - desc PDIR00"]
pub type Pdir00R = crate::BitReader;
#[doc = "Field `PDIR00` writer - desc PDIR00"]
pub type Pdir00W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR01` reader - desc PDIR01"]
pub type Pdir01R = crate::BitReader;
#[doc = "Field `PDIR01` writer - desc PDIR01"]
pub type Pdir01W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR02` reader - desc PDIR02"]
pub type Pdir02R = crate::BitReader;
#[doc = "Field `PDIR02` writer - desc PDIR02"]
pub type Pdir02W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR03` reader - desc PDIR03"]
pub type Pdir03R = crate::BitReader;
#[doc = "Field `PDIR03` writer - desc PDIR03"]
pub type Pdir03W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR04` reader - desc PDIR04"]
pub type Pdir04R = crate::BitReader;
#[doc = "Field `PDIR04` writer - desc PDIR04"]
pub type Pdir04W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR05` reader - desc PDIR05"]
pub type Pdir05R = crate::BitReader;
#[doc = "Field `PDIR05` writer - desc PDIR05"]
pub type Pdir05W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR06` reader - desc PDIR06"]
pub type Pdir06R = crate::BitReader;
#[doc = "Field `PDIR06` writer - desc PDIR06"]
pub type Pdir06W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR07` reader - desc PDIR07"]
pub type Pdir07R = crate::BitReader;
#[doc = "Field `PDIR07` writer - desc PDIR07"]
pub type Pdir07W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR08` reader - desc PDIR08"]
pub type Pdir08R = crate::BitReader;
#[doc = "Field `PDIR08` writer - desc PDIR08"]
pub type Pdir08W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR09` reader - desc PDIR09"]
pub type Pdir09R = crate::BitReader;
#[doc = "Field `PDIR09` writer - desc PDIR09"]
pub type Pdir09W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR10` reader - desc PDIR10"]
pub type Pdir10R = crate::BitReader;
#[doc = "Field `PDIR10` writer - desc PDIR10"]
pub type Pdir10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR11` reader - desc PDIR11"]
pub type Pdir11R = crate::BitReader;
#[doc = "Field `PDIR11` writer - desc PDIR11"]
pub type Pdir11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR12` reader - desc PDIR12"]
pub type Pdir12R = crate::BitReader;
#[doc = "Field `PDIR12` writer - desc PDIR12"]
pub type Pdir12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR13` reader - desc PDIR13"]
pub type Pdir13R = crate::BitReader;
#[doc = "Field `PDIR13` writer - desc PDIR13"]
pub type Pdir13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR14` reader - desc PDIR14"]
pub type Pdir14R = crate::BitReader;
#[doc = "Field `PDIR14` writer - desc PDIR14"]
pub type Pdir14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDIR15` reader - desc PDIR15"]
pub type Pdir15R = crate::BitReader;
#[doc = "Field `PDIR15` writer - desc PDIR15"]
pub type Pdir15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc PDIR00"]
    #[inline(always)]
    pub fn pdir00(&self) -> Pdir00R {
        Pdir00R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc PDIR01"]
    #[inline(always)]
    pub fn pdir01(&self) -> Pdir01R {
        Pdir01R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc PDIR02"]
    #[inline(always)]
    pub fn pdir02(&self) -> Pdir02R {
        Pdir02R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc PDIR03"]
    #[inline(always)]
    pub fn pdir03(&self) -> Pdir03R {
        Pdir03R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - desc PDIR04"]
    #[inline(always)]
    pub fn pdir04(&self) -> Pdir04R {
        Pdir04R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - desc PDIR05"]
    #[inline(always)]
    pub fn pdir05(&self) -> Pdir05R {
        Pdir05R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - desc PDIR06"]
    #[inline(always)]
    pub fn pdir06(&self) -> Pdir06R {
        Pdir06R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - desc PDIR07"]
    #[inline(always)]
    pub fn pdir07(&self) -> Pdir07R {
        Pdir07R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - desc PDIR08"]
    #[inline(always)]
    pub fn pdir08(&self) -> Pdir08R {
        Pdir08R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - desc PDIR09"]
    #[inline(always)]
    pub fn pdir09(&self) -> Pdir09R {
        Pdir09R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - desc PDIR10"]
    #[inline(always)]
    pub fn pdir10(&self) -> Pdir10R {
        Pdir10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - desc PDIR11"]
    #[inline(always)]
    pub fn pdir11(&self) -> Pdir11R {
        Pdir11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - desc PDIR12"]
    #[inline(always)]
    pub fn pdir12(&self) -> Pdir12R {
        Pdir12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - desc PDIR13"]
    #[inline(always)]
    pub fn pdir13(&self) -> Pdir13R {
        Pdir13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - desc PDIR14"]
    #[inline(always)]
    pub fn pdir14(&self) -> Pdir14R {
        Pdir14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - desc PDIR15"]
    #[inline(always)]
    pub fn pdir15(&self) -> Pdir15R {
        Pdir15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc PDIR00"]
    #[inline(always)]
    pub fn pdir00(&mut self) -> Pdir00W<'_, Pevntdirr1Spec> {
        Pdir00W::new(self, 0)
    }
    #[doc = "Bit 1 - desc PDIR01"]
    #[inline(always)]
    pub fn pdir01(&mut self) -> Pdir01W<'_, Pevntdirr1Spec> {
        Pdir01W::new(self, 1)
    }
    #[doc = "Bit 2 - desc PDIR02"]
    #[inline(always)]
    pub fn pdir02(&mut self) -> Pdir02W<'_, Pevntdirr1Spec> {
        Pdir02W::new(self, 2)
    }
    #[doc = "Bit 3 - desc PDIR03"]
    #[inline(always)]
    pub fn pdir03(&mut self) -> Pdir03W<'_, Pevntdirr1Spec> {
        Pdir03W::new(self, 3)
    }
    #[doc = "Bit 4 - desc PDIR04"]
    #[inline(always)]
    pub fn pdir04(&mut self) -> Pdir04W<'_, Pevntdirr1Spec> {
        Pdir04W::new(self, 4)
    }
    #[doc = "Bit 5 - desc PDIR05"]
    #[inline(always)]
    pub fn pdir05(&mut self) -> Pdir05W<'_, Pevntdirr1Spec> {
        Pdir05W::new(self, 5)
    }
    #[doc = "Bit 6 - desc PDIR06"]
    #[inline(always)]
    pub fn pdir06(&mut self) -> Pdir06W<'_, Pevntdirr1Spec> {
        Pdir06W::new(self, 6)
    }
    #[doc = "Bit 7 - desc PDIR07"]
    #[inline(always)]
    pub fn pdir07(&mut self) -> Pdir07W<'_, Pevntdirr1Spec> {
        Pdir07W::new(self, 7)
    }
    #[doc = "Bit 8 - desc PDIR08"]
    #[inline(always)]
    pub fn pdir08(&mut self) -> Pdir08W<'_, Pevntdirr1Spec> {
        Pdir08W::new(self, 8)
    }
    #[doc = "Bit 9 - desc PDIR09"]
    #[inline(always)]
    pub fn pdir09(&mut self) -> Pdir09W<'_, Pevntdirr1Spec> {
        Pdir09W::new(self, 9)
    }
    #[doc = "Bit 10 - desc PDIR10"]
    #[inline(always)]
    pub fn pdir10(&mut self) -> Pdir10W<'_, Pevntdirr1Spec> {
        Pdir10W::new(self, 10)
    }
    #[doc = "Bit 11 - desc PDIR11"]
    #[inline(always)]
    pub fn pdir11(&mut self) -> Pdir11W<'_, Pevntdirr1Spec> {
        Pdir11W::new(self, 11)
    }
    #[doc = "Bit 12 - desc PDIR12"]
    #[inline(always)]
    pub fn pdir12(&mut self) -> Pdir12W<'_, Pevntdirr1Spec> {
        Pdir12W::new(self, 12)
    }
    #[doc = "Bit 13 - desc PDIR13"]
    #[inline(always)]
    pub fn pdir13(&mut self) -> Pdir13W<'_, Pevntdirr1Spec> {
        Pdir13W::new(self, 13)
    }
    #[doc = "Bit 14 - desc PDIR14"]
    #[inline(always)]
    pub fn pdir14(&mut self) -> Pdir14W<'_, Pevntdirr1Spec> {
        Pdir14W::new(self, 14)
    }
    #[doc = "Bit 15 - desc PDIR15"]
    #[inline(always)]
    pub fn pdir15(&mut self) -> Pdir15W<'_, Pevntdirr1Spec> {
        Pdir15W::new(self, 15)
    }
}
#[doc = "desc PEVNTDIRR1\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntdirr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntdirr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pevntdirr1Spec;
impl crate::RegisterSpec for Pevntdirr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pevntdirr1::R`](R) reader structure"]
impl crate::Readable for Pevntdirr1Spec {}
#[doc = "`write(|w| ..)` method takes [`pevntdirr1::W`](W) writer structure"]
impl crate::Writable for Pevntdirr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PEVNTDIRR1 to value 0"]
impl crate::Resettable for Pevntdirr1Spec {}
