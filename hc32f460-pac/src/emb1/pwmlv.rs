#[doc = "Register `PWMLV` reader"]
pub type R = crate::R<PwmlvSpec>;
#[doc = "Register `PWMLV` writer"]
pub type W = crate::W<PwmlvSpec>;
#[doc = "Field `PWMLV` reader - desc PWMLV"]
pub type PwmlvR = crate::FieldReader;
#[doc = "Field `PWMLV` writer - desc PWMLV"]
pub type PwmlvW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - desc PWMLV"]
    #[inline(always)]
    pub fn pwmlv(&self) -> PwmlvR {
        PwmlvR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - desc PWMLV"]
    #[inline(always)]
    pub fn pwmlv(&mut self) -> PwmlvW<'_, PwmlvSpec> {
        PwmlvW::new(self, 0)
    }
}
#[doc = "desc PWMLV\n\nYou can [`read`](crate::Reg::read) this register and get [`pwmlv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwmlv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmlvSpec;
impl crate::RegisterSpec for PwmlvSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwmlv::R`](R) reader structure"]
impl crate::Readable for PwmlvSpec {}
#[doc = "`write(|w| ..)` method takes [`pwmlv::W`](W) writer structure"]
impl crate::Writable for PwmlvSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PWMLV to value 0"]
impl crate::Resettable for PwmlvSpec {}
