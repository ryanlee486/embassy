#[doc = "Register `AWDCHSR0` reader"]
pub type R = crate::R<Awdchsr0Spec>;
#[doc = "Register `AWDCHSR0` writer"]
pub type W = crate::W<Awdchsr0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc AWDCHSR0\n\nYou can [`read`](crate::Reg::read) this register and get [`awdchsr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`awdchsr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Awdchsr0Spec;
impl crate::RegisterSpec for Awdchsr0Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`awdchsr0::R`](R) reader structure"]
impl crate::Readable for Awdchsr0Spec {}
#[doc = "`write(|w| ..)` method takes [`awdchsr0::W`](W) writer structure"]
impl crate::Writable for Awdchsr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AWDCHSR0 to value 0"]
impl crate::Resettable for Awdchsr0Spec {}
