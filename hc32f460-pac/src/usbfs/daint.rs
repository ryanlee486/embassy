#[doc = "Register `DAINT` reader"]
pub type R = crate::R<DaintSpec>;
#[doc = "Field `IEPINT` reader - desc IEPINT"]
pub type IepintR = crate::FieldReader;
#[doc = "Field `OEPINT` reader - desc OEPINT"]
pub type OepintR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - desc IEPINT"]
    #[inline(always)]
    pub fn iepint(&self) -> IepintR {
        IepintR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 16:21 - desc OEPINT"]
    #[inline(always)]
    pub fn oepint(&self) -> OepintR {
        OepintR::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
#[doc = "desc DAINT\n\nYou can [`read`](crate::Reg::read) this register and get [`daint::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DaintSpec;
impl crate::RegisterSpec for DaintSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`daint::R`](R) reader structure"]
impl crate::Readable for DaintSpec {}
#[doc = "`reset()` method sets DAINT to value 0"]
impl crate::Resettable for DaintSpec {}
