#[doc = "Register `AVCHSELR1` reader"]
pub type R = crate::R<Avchselr1Spec>;
#[doc = "Register `AVCHSELR1` writer"]
pub type W = crate::W<Avchselr1Spec>;
#[doc = "Field `AVCHSEL16` reader - desc AVCHSEL16"]
pub type Avchsel16R = crate::BitReader;
#[doc = "Field `AVCHSEL16` writer - desc AVCHSEL16"]
pub type Avchsel16W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc AVCHSEL16"]
    #[inline(always)]
    pub fn avchsel16(&self) -> Avchsel16R {
        Avchsel16R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc AVCHSEL16"]
    #[inline(always)]
    pub fn avchsel16(&mut self) -> Avchsel16W<'_, Avchselr1Spec> {
        Avchsel16W::new(self, 0)
    }
}
#[doc = "desc AVCHSELR1\n\nYou can [`read`](crate::Reg::read) this register and get [`avchselr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`avchselr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Avchselr1Spec;
impl crate::RegisterSpec for Avchselr1Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`avchselr1::R`](R) reader structure"]
impl crate::Readable for Avchselr1Spec {}
#[doc = "`write(|w| ..)` method takes [`avchselr1::W`](W) writer structure"]
impl crate::Writable for Avchselr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AVCHSELR1 to value 0"]
impl crate::Resettable for Avchselr1Spec {}
