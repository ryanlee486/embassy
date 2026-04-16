#[doc = "Register `CHSELRB1` reader"]
pub type R = crate::R<Chselrb1Spec>;
#[doc = "Register `CHSELRB1` writer"]
pub type W = crate::W<Chselrb1Spec>;
#[doc = "Field `CHSELB16` reader - desc CHSELB16"]
pub type Chselb16R = crate::BitReader;
#[doc = "Field `CHSELB16` writer - desc CHSELB16"]
pub type Chselb16W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc CHSELB16"]
    #[inline(always)]
    pub fn chselb16(&self) -> Chselb16R {
        Chselb16R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc CHSELB16"]
    #[inline(always)]
    pub fn chselb16(&mut self) -> Chselb16W<'_, Chselrb1Spec> {
        Chselb16W::new(self, 0)
    }
}
#[doc = "desc CHSELRB1\n\nYou can [`read`](crate::Reg::read) this register and get [`chselrb1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chselrb1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Chselrb1Spec;
impl crate::RegisterSpec for Chselrb1Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`chselrb1::R`](R) reader structure"]
impl crate::Readable for Chselrb1Spec {}
#[doc = "`write(|w| ..)` method takes [`chselrb1::W`](W) writer structure"]
impl crate::Writable for Chselrb1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CHSELRB1 to value 0"]
impl crate::Resettable for Chselrb1Spec {}
