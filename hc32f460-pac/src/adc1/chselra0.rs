#[doc = "Register `CHSELRA0` reader"]
pub type R = crate::R<Chselra0Spec>;
#[doc = "Register `CHSELRA0` writer"]
pub type W = crate::W<Chselra0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc CHSELRA0\n\nYou can [`read`](crate::Reg::read) this register and get [`chselra0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chselra0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Chselra0Spec;
impl crate::RegisterSpec for Chselra0Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`chselra0::R`](R) reader structure"]
impl crate::Readable for Chselra0Spec {}
#[doc = "`write(|w| ..)` method takes [`chselra0::W`](W) writer structure"]
impl crate::Writable for Chselra0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CHSELRA0 to value 0"]
impl crate::Resettable for Chselra0Spec {}
