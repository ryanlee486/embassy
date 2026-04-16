#[doc = "Register `DAINTMSK` reader"]
pub type R = crate::R<DaintmskSpec>;
#[doc = "Field `IEPINTM` reader - desc IEPINTM"]
pub type IepintmR = crate::FieldReader;
#[doc = "Field `OEPINTM` reader - desc OEPINTM"]
pub type OepintmR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - desc IEPINTM"]
    #[inline(always)]
    pub fn iepintm(&self) -> IepintmR {
        IepintmR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 16:21 - desc OEPINTM"]
    #[inline(always)]
    pub fn oepintm(&self) -> OepintmR {
        OepintmR::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
#[doc = "desc DAINTMSK\n\nYou can [`read`](crate::Reg::read) this register and get [`daintmsk::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DaintmskSpec;
impl crate::RegisterSpec for DaintmskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`daintmsk::R`](R) reader structure"]
impl crate::Readable for DaintmskSpec {}
#[doc = "`reset()` method sets DAINTMSK to value 0"]
impl crate::Resettable for DaintmskSpec {}
