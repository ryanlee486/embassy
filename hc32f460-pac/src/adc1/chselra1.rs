#[doc = "Register `CHSELRA1` reader"]
pub type R = crate::R<Chselra1Spec>;
#[doc = "Register `CHSELRA1` writer"]
pub type W = crate::W<Chselra1Spec>;
#[doc = "Field `CHSELA16` reader - desc CHSELA16"]
pub type Chsela16R = crate::BitReader;
#[doc = "Field `CHSELA16` writer - desc CHSELA16"]
pub type Chsela16W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc CHSELA16"]
    #[inline(always)]
    pub fn chsela16(&self) -> Chsela16R {
        Chsela16R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc CHSELA16"]
    #[inline(always)]
    pub fn chsela16(&mut self) -> Chsela16W<'_, Chselra1Spec> {
        Chsela16W::new(self, 0)
    }
}
#[doc = "desc CHSELRA1\n\nYou can [`read`](crate::Reg::read) this register and get [`chselra1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chselra1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Chselra1Spec;
impl crate::RegisterSpec for Chselra1Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`chselra1::R`](R) reader structure"]
impl crate::Readable for Chselra1Spec {}
#[doc = "`write(|w| ..)` method takes [`chselra1::W`](W) writer structure"]
impl crate::Writable for Chselra1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CHSELRA1 to value 0"]
impl crate::Resettable for Chselra1Spec {}
