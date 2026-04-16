#[doc = "Register `INT_SFTTRG` writer"]
pub type W = crate::W<IntSfttrgSpec>;
#[doc = "Field `STRG` writer - desc STRG"]
pub type StrgW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - desc STRG"]
    #[inline(always)]
    pub fn strg(&mut self) -> StrgW<'_, IntSfttrgSpec> {
        StrgW::new(self, 0)
    }
}
#[doc = "desc INT_SFTTRG\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_sfttrg::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntSfttrgSpec;
impl crate::RegisterSpec for IntSfttrgSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_sfttrg::W`](W) writer structure"]
impl crate::Writable for IntSfttrgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_SFTTRG to value 0"]
impl crate::Resettable for IntSfttrgSpec {}
