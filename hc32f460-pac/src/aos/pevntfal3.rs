#[doc = "Register `PEVNTFAL3` reader"]
pub type R = crate::R<Pevntfal3Spec>;
#[doc = "Register `PEVNTFAL3` writer"]
pub type W = crate::W<Pevntfal3Spec>;
#[doc = "Field `FAL00` reader - desc FAL00"]
pub type Fal00R = crate::BitReader;
#[doc = "Field `FAL00` writer - desc FAL00"]
pub type Fal00W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL01` reader - desc FAL01"]
pub type Fal01R = crate::BitReader;
#[doc = "Field `FAL01` writer - desc FAL01"]
pub type Fal01W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL02` reader - desc FAL02"]
pub type Fal02R = crate::BitReader;
#[doc = "Field `FAL02` writer - desc FAL02"]
pub type Fal02W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL03` reader - desc FAL03"]
pub type Fal03R = crate::BitReader;
#[doc = "Field `FAL03` writer - desc FAL03"]
pub type Fal03W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL04` reader - desc FAL04"]
pub type Fal04R = crate::BitReader;
#[doc = "Field `FAL04` writer - desc FAL04"]
pub type Fal04W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL05` reader - desc FAL05"]
pub type Fal05R = crate::BitReader;
#[doc = "Field `FAL05` writer - desc FAL05"]
pub type Fal05W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL06` reader - desc FAL06"]
pub type Fal06R = crate::BitReader;
#[doc = "Field `FAL06` writer - desc FAL06"]
pub type Fal06W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL07` reader - desc FAL07"]
pub type Fal07R = crate::BitReader;
#[doc = "Field `FAL07` writer - desc FAL07"]
pub type Fal07W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL08` reader - desc FAL08"]
pub type Fal08R = crate::BitReader;
#[doc = "Field `FAL08` writer - desc FAL08"]
pub type Fal08W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL09` reader - desc FAL09"]
pub type Fal09R = crate::BitReader;
#[doc = "Field `FAL09` writer - desc FAL09"]
pub type Fal09W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL10` reader - desc FAL10"]
pub type Fal10R = crate::BitReader;
#[doc = "Field `FAL10` writer - desc FAL10"]
pub type Fal10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL11` reader - desc FAL11"]
pub type Fal11R = crate::BitReader;
#[doc = "Field `FAL11` writer - desc FAL11"]
pub type Fal11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL12` reader - desc FAL12"]
pub type Fal12R = crate::BitReader;
#[doc = "Field `FAL12` writer - desc FAL12"]
pub type Fal12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL13` reader - desc FAL13"]
pub type Fal13R = crate::BitReader;
#[doc = "Field `FAL13` writer - desc FAL13"]
pub type Fal13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL14` reader - desc FAL14"]
pub type Fal14R = crate::BitReader;
#[doc = "Field `FAL14` writer - desc FAL14"]
pub type Fal14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FAL15` reader - desc FAL15"]
pub type Fal15R = crate::BitReader;
#[doc = "Field `FAL15` writer - desc FAL15"]
pub type Fal15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc FAL00"]
    #[inline(always)]
    pub fn fal00(&self) -> Fal00R {
        Fal00R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc FAL01"]
    #[inline(always)]
    pub fn fal01(&self) -> Fal01R {
        Fal01R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc FAL02"]
    #[inline(always)]
    pub fn fal02(&self) -> Fal02R {
        Fal02R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc FAL03"]
    #[inline(always)]
    pub fn fal03(&self) -> Fal03R {
        Fal03R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - desc FAL04"]
    #[inline(always)]
    pub fn fal04(&self) -> Fal04R {
        Fal04R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - desc FAL05"]
    #[inline(always)]
    pub fn fal05(&self) -> Fal05R {
        Fal05R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - desc FAL06"]
    #[inline(always)]
    pub fn fal06(&self) -> Fal06R {
        Fal06R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - desc FAL07"]
    #[inline(always)]
    pub fn fal07(&self) -> Fal07R {
        Fal07R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - desc FAL08"]
    #[inline(always)]
    pub fn fal08(&self) -> Fal08R {
        Fal08R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - desc FAL09"]
    #[inline(always)]
    pub fn fal09(&self) -> Fal09R {
        Fal09R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - desc FAL10"]
    #[inline(always)]
    pub fn fal10(&self) -> Fal10R {
        Fal10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - desc FAL11"]
    #[inline(always)]
    pub fn fal11(&self) -> Fal11R {
        Fal11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - desc FAL12"]
    #[inline(always)]
    pub fn fal12(&self) -> Fal12R {
        Fal12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - desc FAL13"]
    #[inline(always)]
    pub fn fal13(&self) -> Fal13R {
        Fal13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - desc FAL14"]
    #[inline(always)]
    pub fn fal14(&self) -> Fal14R {
        Fal14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - desc FAL15"]
    #[inline(always)]
    pub fn fal15(&self) -> Fal15R {
        Fal15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc FAL00"]
    #[inline(always)]
    pub fn fal00(&mut self) -> Fal00W<'_, Pevntfal3Spec> {
        Fal00W::new(self, 0)
    }
    #[doc = "Bit 1 - desc FAL01"]
    #[inline(always)]
    pub fn fal01(&mut self) -> Fal01W<'_, Pevntfal3Spec> {
        Fal01W::new(self, 1)
    }
    #[doc = "Bit 2 - desc FAL02"]
    #[inline(always)]
    pub fn fal02(&mut self) -> Fal02W<'_, Pevntfal3Spec> {
        Fal02W::new(self, 2)
    }
    #[doc = "Bit 3 - desc FAL03"]
    #[inline(always)]
    pub fn fal03(&mut self) -> Fal03W<'_, Pevntfal3Spec> {
        Fal03W::new(self, 3)
    }
    #[doc = "Bit 4 - desc FAL04"]
    #[inline(always)]
    pub fn fal04(&mut self) -> Fal04W<'_, Pevntfal3Spec> {
        Fal04W::new(self, 4)
    }
    #[doc = "Bit 5 - desc FAL05"]
    #[inline(always)]
    pub fn fal05(&mut self) -> Fal05W<'_, Pevntfal3Spec> {
        Fal05W::new(self, 5)
    }
    #[doc = "Bit 6 - desc FAL06"]
    #[inline(always)]
    pub fn fal06(&mut self) -> Fal06W<'_, Pevntfal3Spec> {
        Fal06W::new(self, 6)
    }
    #[doc = "Bit 7 - desc FAL07"]
    #[inline(always)]
    pub fn fal07(&mut self) -> Fal07W<'_, Pevntfal3Spec> {
        Fal07W::new(self, 7)
    }
    #[doc = "Bit 8 - desc FAL08"]
    #[inline(always)]
    pub fn fal08(&mut self) -> Fal08W<'_, Pevntfal3Spec> {
        Fal08W::new(self, 8)
    }
    #[doc = "Bit 9 - desc FAL09"]
    #[inline(always)]
    pub fn fal09(&mut self) -> Fal09W<'_, Pevntfal3Spec> {
        Fal09W::new(self, 9)
    }
    #[doc = "Bit 10 - desc FAL10"]
    #[inline(always)]
    pub fn fal10(&mut self) -> Fal10W<'_, Pevntfal3Spec> {
        Fal10W::new(self, 10)
    }
    #[doc = "Bit 11 - desc FAL11"]
    #[inline(always)]
    pub fn fal11(&mut self) -> Fal11W<'_, Pevntfal3Spec> {
        Fal11W::new(self, 11)
    }
    #[doc = "Bit 12 - desc FAL12"]
    #[inline(always)]
    pub fn fal12(&mut self) -> Fal12W<'_, Pevntfal3Spec> {
        Fal12W::new(self, 12)
    }
    #[doc = "Bit 13 - desc FAL13"]
    #[inline(always)]
    pub fn fal13(&mut self) -> Fal13W<'_, Pevntfal3Spec> {
        Fal13W::new(self, 13)
    }
    #[doc = "Bit 14 - desc FAL14"]
    #[inline(always)]
    pub fn fal14(&mut self) -> Fal14W<'_, Pevntfal3Spec> {
        Fal14W::new(self, 14)
    }
    #[doc = "Bit 15 - desc FAL15"]
    #[inline(always)]
    pub fn fal15(&mut self) -> Fal15W<'_, Pevntfal3Spec> {
        Fal15W::new(self, 15)
    }
}
#[doc = "desc PEVNTFAL3\n\nYou can [`read`](crate::Reg::read) this register and get [`pevntfal3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pevntfal3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pevntfal3Spec;
impl crate::RegisterSpec for Pevntfal3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pevntfal3::R`](R) reader structure"]
impl crate::Readable for Pevntfal3Spec {}
#[doc = "`write(|w| ..)` method takes [`pevntfal3::W`](W) writer structure"]
impl crate::Writable for Pevntfal3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PEVNTFAL3 to value 0"]
impl crate::Resettable for Pevntfal3Spec {}
