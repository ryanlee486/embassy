#[doc = "Register `CHSELRB0` reader"]
pub type R = crate::R<Chselrb0Spec>;
#[doc = "Register `CHSELRB0` writer"]
pub type W = crate::W<Chselrb0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "desc CHSELRB0\n\nYou can [`read`](crate::Reg::read) this register and get [`chselrb0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chselrb0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Chselrb0Spec;
impl crate::RegisterSpec for Chselrb0Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`chselrb0::R`](R) reader structure"]
impl crate::Readable for Chselrb0Spec {}
#[doc = "`write(|w| ..)` method takes [`chselrb0::W`](W) writer structure"]
impl crate::Writable for Chselrb0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CHSELRB0 to value 0"]
impl crate::Resettable for Chselrb0Spec {}
