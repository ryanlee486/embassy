#[doc = "Register `UQID3` reader"]
pub type R = crate::R<Uqid3Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
#[doc = "desc UQID3\n\nYou can [`read`](crate::Reg::read) this register and get [`uqid3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Uqid3Spec;
impl crate::RegisterSpec for Uqid3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uqid3::R`](R) reader structure"]
impl crate::Readable for Uqid3Spec {}
#[doc = "`reset()` method sets UQID3 to value 0"]
impl crate::Resettable for Uqid3Spec {}
