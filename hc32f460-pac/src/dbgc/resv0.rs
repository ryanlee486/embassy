#[doc = "Register `RESV0` reader"]
pub type R = crate::R<Resv0Spec>;
#[doc = "Register `RESV0` writer"]
pub type W = crate::W<Resv0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc RESV0\n\nYou can [`read`](crate::Reg::read) this register and get [`resv0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`resv0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Resv0Spec;
impl crate::RegisterSpec for Resv0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`resv0::R`](R) reader structure"]
impl crate::Readable for Resv0Spec {}
#[doc = "`write(|w| ..)` method takes [`resv0::W`](W) writer structure"]
impl crate::Writable for Resv0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RESV0 to value 0"]
impl crate::Resettable for Resv0Spec {}
