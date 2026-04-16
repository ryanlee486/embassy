#[doc = "Register `AWDSR1` reader"]
pub type R = crate::R<Awdsr1Spec>;
#[doc = "Register `AWDSR1` writer"]
pub type W = crate::W<Awdsr1Spec>;
#[doc = "Field `AWDF16` reader - desc AWDF16"]
pub type Awdf16R = crate::BitReader;
#[doc = "Field `AWDF16` writer - desc AWDF16"]
pub type Awdf16W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc AWDF16"]
    #[inline(always)]
    pub fn awdf16(&self) -> Awdf16R {
        Awdf16R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc AWDF16"]
    #[inline(always)]
    pub fn awdf16(&mut self) -> Awdf16W<'_, Awdsr1Spec> {
        Awdf16W::new(self, 0)
    }
}
#[doc = "desc AWDSR1\n\nYou can [`read`](crate::Reg::read) this register and get [`awdsr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`awdsr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Awdsr1Spec;
impl crate::RegisterSpec for Awdsr1Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`awdsr1::R`](R) reader structure"]
impl crate::Readable for Awdsr1Spec {}
#[doc = "`write(|w| ..)` method takes [`awdsr1::W`](W) writer structure"]
impl crate::Writable for Awdsr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AWDSR1 to value 0"]
impl crate::Resettable for Awdsr1Spec {}
