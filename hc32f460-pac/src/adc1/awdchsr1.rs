#[doc = "Register `AWDCHSR1` reader"]
pub type R = crate::R<Awdchsr1Spec>;
#[doc = "Register `AWDCHSR1` writer"]
pub type W = crate::W<Awdchsr1Spec>;
#[doc = "Field `AWDCH16` reader - desc AWDCH16"]
pub type Awdch16R = crate::BitReader;
#[doc = "Field `AWDCH16` writer - desc AWDCH16"]
pub type Awdch16W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc AWDCH16"]
    #[inline(always)]
    pub fn awdch16(&self) -> Awdch16R {
        Awdch16R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc AWDCH16"]
    #[inline(always)]
    pub fn awdch16(&mut self) -> Awdch16W<'_, Awdchsr1Spec> {
        Awdch16W::new(self, 0)
    }
}
#[doc = "desc AWDCHSR1\n\nYou can [`read`](crate::Reg::read) this register and get [`awdchsr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`awdchsr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Awdchsr1Spec;
impl crate::RegisterSpec for Awdchsr1Spec {
    type Ux = u16;
}
#[doc = "`read()` method returns [`awdchsr1::R`](R) reader structure"]
impl crate::Readable for Awdchsr1Spec {}
#[doc = "`write(|w| ..)` method takes [`awdchsr1::W`](W) writer structure"]
impl crate::Writable for Awdchsr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AWDCHSR1 to value 0"]
impl crate::Resettable for Awdchsr1Spec {}
