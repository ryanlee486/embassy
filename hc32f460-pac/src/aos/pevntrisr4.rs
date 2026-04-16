#[doc = "Register `PEVNTRISR4` reader"]
pub type R = crate::R<Pevntrisr4Spec>;
#[doc = "Register `PEVNTRISR4` writer"]
pub type W = crate::W<Pevntrisr4Spec>;
#[doc = "Field `RIS00` reader - desc RIS00"]
pub type Ris00R = crate::BitReader;
#[doc = "Field `RIS00` writer - desc RIS00"]
pub type Ris00W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS01` reader - desc RIS01"]
pub type Ris01R = crate::BitReader;
#[doc = "Field `RIS01` writer - desc RIS01"]
pub type Ris01W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS02` reader - desc RIS02"]
pub type Ris02R = crate::BitReader;
#[doc = "Field `RIS02` writer - desc RIS02"]
pub type Ris02W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS03` reader - desc RIS03"]
pub type Ris03R = crate::BitReader;
#[doc = "Field `RIS03` writer - desc RIS03"]
pub type Ris03W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS04` reader - desc RIS04"]
pub type Ris04R = crate::BitReader;
#[doc = "Field `RIS04` writer - desc RIS04"]
pub type Ris04W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS05` reader - desc RIS05"]
pub type Ris05R = crate::BitReader;
#[doc = "Field `RIS05` writer - desc RIS05"]
pub type Ris05W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS06` reader - desc RIS06"]
pub type Ris06R = crate::BitReader;
#[doc = "Field `RIS06` writer - desc RIS06"]
pub type Ris06W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS07` reader - desc RIS07"]
pub type Ris07R = crate::BitReader;
#[doc = "Field `RIS07` writer - desc RIS07"]
pub type Ris07W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS08` reader - desc RIS08"]
pub type Ris08R = crate::BitReader;
#[doc = "Field `RIS08` writer - desc RIS08"]
pub type Ris08W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS09` reader - desc RIS09"]
pub type Ris09R = crate::BitReader;
#[doc = "Field `RIS09` writer - desc RIS09"]
pub type Ris09W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS10` reader - desc RIS10"]
pub type Ris10R = crate::BitReader;
#[doc = "Field `RIS10` writer - desc RIS10"]
pub type Ris10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS11` reader - desc RIS11"]
pub type Ris11R = crate::BitReader;
#[doc = "Field `RIS11` writer - desc RIS11"]
pub type Ris11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS12` reader - desc RIS12"]
pub type Ris12R = crate::BitReader;
#[doc = "Field `RIS12` writer - desc RIS12"]
pub type Ris12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS13` reader - desc RIS13"]
pub type Ris13R = crate::BitReader;
#[doc = "Field `RIS13` writer - desc RIS13"]
pub type Ris13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS14` reader - desc RIS14"]
pub type Ris14R = crate::BitReader;
#[doc = "Field `RIS14` writer - desc RIS14"]
pub type Ris14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RIS15` reader - desc RIS15"]
pub type Ris15R = crate::BitReader;
#[doc = "Field `RIS15` writer - desc RIS15"]
pub type Ris15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc RIS00"]
    #[inline(always)]
    pub fn ris00(&self) -> Ris00R {
        Ris00R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc RIS01"]
    #[inline(always)]
    pub fn ris01(&self) -> Ris01R {
        Ris01R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc RIS02"]
    #[inline(always)]
    pub fn ris02(&self) -> Ris02R {
        Ris02R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc RIS03"]
    #[inline(always)]
    pub fn ris03(&self) -> Ris03R {
        Ris03R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - desc RIS04"]
    #[inline(always)]
    pub fn ris04(&self) -> Ris04R {
        Ris04R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - desc RIS05"]
    #[inline(always)]
    pub fn ris05(&self) -> Ris05R {
        Ris05R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - desc RIS06"]
    #[inline(always)]
    pub fn ris06(&self) -> Ris06R {
        Ris06R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - desc RIS07"]
    #[inline(always)]
    pub fn ris07(&self) -> Ris07R {
        Ris07R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - desc RIS08"]
    #[inline(always)]
    pub fn ris08(&self) -> Ris08R {
        Ris08R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - desc RIS09"]
    #[inline(always)]
    pub fn ris09(&self) -> Ris09R {
        Ris09R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - desc RIS10"]
    #[inline(always)]
    pub fn ris10(&self) -> Ris10R {
        Ris10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - desc RIS11"]
    #[inline(always)]
    pub fn ris11(&self) -> Ris11R {
        Ris11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - desc RIS12"]
    #[inline(always)]
    pub fn ris12(&self) -> Ris12R {
        Ris12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - desc RIS13"]
    #[inline(always)]
    pub fn ris13(&self) -> Ris13R {
        Ris13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - desc RIS14"]
    #[inline(always)]
    pub fn ris14(&self) -> Ris14R {
        Ris14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - desc RIS15"]
    #[inline(always)]
    pub fn ris15(&self) -> Ris15R {
        Ris15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc RIS00"]
    #[inline(always)]
    pub fn ris00(&mut self) -> Ris00W<'_, Pevntrisr4Spec> {
        Ris00W::new(self, 0)
    }
    #[doc = "Bit 1 - desc RIS01"]
    #[inline(always)]
    pub fn ris01(&mut self) -> Ris01W<'_, Pevntrisr4Spec> {
        Ris01W::new(self, 1)
    }
    #[doc = "Bit 2 - desc RIS02"]
    #[inline(always)]
    pub fn ris02(&mut self) -> Ris02W<'_, Pevntrisr4Spec> {
        Ris02W::new(self, 2)
    }
    #[doc = "Bit 3 - desc RIS03"]
    #[inline(always)]
    pub fn ris03(&mut self) -> Ris03W<'_, Pevntrisr4Spec> {
        Ris03W::new(self, 3)
    }
    #[doc = "Bit 4 - desc RIS04"]
    #[inline(always)]
    pub fn ris04(&mut self) -> Ris04W<'_, Pevntrisr4Spec> {
        Ris04W::new(self, 4)
    }
    #[doc = "Bit 5 - desc RIS05"]
    #[inline(always)]
    pub fn ris05(&mut self) -> Ris05W<'_, Pevntrisr4Spec> {
        Ris05W::new(self, 5)
    }
    #[doc = "Bit 6 - desc RIS06"]
    #[inline(always)]
    pub fn ris06(&mut self) -> Ris06W<'_, Pevntrisr4Spec> {
        Ris06W::new(self, 6)
    }
    #[doc = "Bit 7 - desc RIS07"]
    #[inline(always)]
    pub fn ris07(&mut self) -> Ris07W<'_, Pevntrisr4Spec> {
        Ris07W::new(self, 7)
    }
    #[doc = "Bit 8 - desc RIS08"]
    #[inline(always)]
    pub fn ris08(&mut self) -> Ris08W<'_, Pevntrisr4Spec> {
        Ris08W::new(self, 8)
    }
    #[doc = "Bit 9 - desc RIS09"]
    #[inline(always)]
    pub fn ris09(&mut self) -> Ris09W<'_, Pevntrisr4Spec> {
        Ris09W::new(self, 9)
    }
    #[doc = "Bit 10 - desc RIS10"]
    #[inline(always)]
    pub fn ris10(&mut self) -> Ris10W<'_, Pevntrisr4Spec> {
        Ris10W::new(self, 10)
    }
    #[doc = "Bit 11 - desc RIS11"]
    #[inline(always)]
    pub fn ris11(&mut self) -> Ris11W<'_, Pevntrisr4Spec> {
        Ris11W::new(self, 11)
    }
    #[doc = "Bit 12 - desc RIS12"]
    #[inline(always)]
    pub fn ris12(&mut self) -> Ris12W<'_, Pevntrisr4Spec> {
        Ris12W::new(self, 12)
    }
    #[doc = "Bit 13 - desc RIS13"]
    #[inline(always)]
    pub fn ris13(&mut self) -> Ris13W<'_, Pevntrisr4Spec> {
        Ris13W::new(self, 13)
    }
    #[doc = "Bit 14 - desc RIS14"]
    #[inline(always)]
    pub fn ris14(&mut self) -> Ris14W<'_, Pevntrisr4Spec> {
        Ris14W::new(self, 14)
    }
    #[doc = "Bit 15 - desc RIS15"]
    #[inline(always)]
    pub fn ris15(&mut self) -> Ris15W<'_, Pevntrisr4Spec> {
        Ris15W::new(self, 15)
    }
}
#[doc = "desc PEVNTRISR4\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntrisr4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntrisr4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pevntrisr4Spec;
impl crate::RegisterSpec for Pevntrisr4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pevntrisr4::R`](R) reader structure"]
impl crate::Readable for Pevntrisr4Spec {}
#[doc = "`write(|w| ..)` method takes [`pevntrisr4::W`](W) writer structure"]
impl crate::Writable for Pevntrisr4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PEVNTRISR4 to value 0"]
impl crate::Resettable for Pevntrisr4Spec {}
