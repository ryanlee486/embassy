#[doc = "Register `AVCHSELR0` reader"]
pub type R = crate::R<Avchselr0Spec>;
#[doc = "Register `AVCHSELR0` writer"]
pub type W = crate::W<Avchselr0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc AVCHSELR0\n\nYou can [`read`](crate::Reg::read) this register and get [`avchselr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`avchselr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Avchselr0Spec;
impl crate::RegisterSpec for Avchselr0Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`avchselr0::R`](R) reader structure"]
impl crate::Readable for Avchselr0Spec {}
#[doc = "`write(|w| ..)` method takes [`avchselr0::W`](W) writer structure"]
impl crate::Writable for Avchselr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AVCHSELR0 to value 0"]
impl crate::Resettable for Avchselr0Spec {}
