#[doc = "Register `STFLR` reader"]
pub type R = crate::R<StflrSpec>;
#[doc = "Register `STFLR` writer"]
pub type W = crate::W<StflrSpec>;
#[doc = "Field `CMAF` reader - desc CMAF"]
pub type CmafR = crate::BitReader;
#[doc = "Field `CMAF` writer - desc CMAF"]
pub type CmafW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CMBF` reader - desc CMBF"]
pub type CmbfR = crate::BitReader;
#[doc = "Field `CMBF` writer - desc CMBF"]
pub type CmbfW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc CMAF"]
    #[inline(always)]
    pub fn cmaf(&self) -> CmafR {
        CmafR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 16 - desc CMBF"]
    #[inline(always)]
    pub fn cmbf(&self) -> CmbfR {
        CmbfR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc CMAF"]
    #[inline(always)]
    pub fn cmaf(&mut self) -> CmafW<'_, StflrSpec> {
        CmafW::new(self, 0)
    }
    #[doc = "Bit 16 - desc CMBF"]
    #[inline(always)]
    pub fn cmbf(&mut self) -> CmbfW<'_, StflrSpec> {
        CmbfW::new(self, 16)
    }
}
#[doc = "desc STFLR\n\nYou can [`read`](crate::Reg::read) this register and get [`stflr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stflr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StflrSpec;
impl crate::RegisterSpec for StflrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stflr::R`](R) reader structure"]
impl crate::Readable for StflrSpec {}
#[doc = "`write(|w| ..)` method takes [`stflr::W`](W) writer structure"]
impl crate::Writable for StflrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STFLR to value 0"]
impl crate::Resettable for StflrSpec {}
