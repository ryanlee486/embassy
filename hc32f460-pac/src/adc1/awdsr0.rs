#[doc = "Register `AWDSR0` reader"]
pub type R = crate::R<Awdsr0Spec>;
#[doc = "Register `AWDSR0` writer"]
pub type W = crate::W<Awdsr0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc AWDSR0\n\nYou can [`read`](crate::Reg::read) this register and get [`awdsr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`awdsr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Awdsr0Spec;
impl crate::RegisterSpec for Awdsr0Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`awdsr0::R`](R) reader structure"]
impl crate::Readable for Awdsr0Spec {}
#[doc = "`write(|w| ..)` method takes [`awdsr0::W`](W) writer structure"]
impl crate::Writable for Awdsr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AWDSR0 to value 0"]
impl crate::Resettable for Awdsr0Spec {}
