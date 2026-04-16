#[doc = "Register `FRANDS` reader"]
pub type R = crate::R<FrandsSpec>;
#[doc = "Register `FRANDS` writer"]
pub type W = crate::W<FrandsSpec>;
#[doc = "Field `FRANDS` reader - desc FRANDS"]
pub type FrandsR = crate::FieldReader<u16>;
#[doc = "Field `FRANDS` writer - desc FRANDS"]
pub type FrandsW<'a, REG> = crate::FieldWriter<'a, REG, 14, u16>;
#[doc = "Field `FRANDFG` reader - desc FRANDFG"]
pub type FrandfgR = crate::BitReader;
#[doc = "Field `FRANDFG` writer - desc FRANDFG"]
pub type FrandfgW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 1:14 - desc FRANDS"]
    #[inline(always)]
    pub fn frands(&self) -> FrandsR {
        FrandsR::new(((self.bits >> 1) & 0x3fff) as u16)
    }
    #[doc = "Bit 16 - desc FRANDFG"]
    #[inline(always)]
    pub fn frandfg(&self) -> FrandfgR {
        FrandfgR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 1:14 - desc FRANDS"]
    #[inline(always)]
    pub fn frands(&mut self) -> FrandsW<'_, FrandsSpec> {
        FrandsW::new(self, 1)
    }
    #[doc = "Bit 16 - desc FRANDFG"]
    #[inline(always)]
    pub fn frandfg(&mut self) -> FrandfgW<'_, FrandsSpec> {
        FrandfgW::new(self, 16)
    }
}
#[doc = "desc FRANDS\n\nYou can [`read`](crate::Reg::read) this register and get [`frands::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`frands::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FrandsSpec;
impl crate::RegisterSpec for FrandsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`frands::R`](R) reader structure"]
impl crate::Readable for FrandsSpec {}
#[doc = "`write(|w| ..)` method takes [`frands::W`](W) writer structure"]
impl crate::Writable for FrandsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FRANDS to value 0"]
impl crate::Resettable for FrandsSpec {}
