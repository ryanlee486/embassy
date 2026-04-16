#[doc = "Register `MPU_IPPR` reader"]
pub type R = crate::R<MpuIpprSpec>;
#[doc = "Register `MPU_IPPR` writer"]
pub type W = crate::W<MpuIpprSpec>;
#[doc = "Field `AESRDP` reader - desc AESRDP"]
pub type AesrdpR = crate::BitReader;
#[doc = "Field `AESRDP` writer - desc AESRDP"]
pub type AesrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AESWRP` reader - desc AESWRP"]
pub type AeswrpR = crate::BitReader;
#[doc = "Field `AESWRP` writer - desc AESWRP"]
pub type AeswrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HASHRDP` reader - desc HASHRDP"]
pub type HashrdpR = crate::BitReader;
#[doc = "Field `HASHRDP` writer - desc HASHRDP"]
pub type HashrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HASHWRP` reader - desc HASHWRP"]
pub type HashwrpR = crate::BitReader;
#[doc = "Field `HASHWRP` writer - desc HASHWRP"]
pub type HashwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRNGRDP` reader - desc TRNGRDP"]
pub type TrngrdpR = crate::BitReader;
#[doc = "Field `TRNGRDP` writer - desc TRNGRDP"]
pub type TrngrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRNGWRP` reader - desc TRNGWRP"]
pub type TrngwrpR = crate::BitReader;
#[doc = "Field `TRNGWRP` writer - desc TRNGWRP"]
pub type TrngwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRCRDP` reader - desc CRCRDP"]
pub type CrcrdpR = crate::BitReader;
#[doc = "Field `CRCRDP` writer - desc CRCRDP"]
pub type CrcrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRCWRP` reader - desc CRCWRP"]
pub type CrcwrpR = crate::BitReader;
#[doc = "Field `CRCWRP` writer - desc CRCWRP"]
pub type CrcwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FMCRDP` reader - desc FMCRDP"]
pub type FmcrdpR = crate::BitReader;
#[doc = "Field `FMCRDP` writer - desc FMCRDP"]
pub type FmcrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FMCWRP` reader - desc FMCWRP"]
pub type FmcwrpR = crate::BitReader;
#[doc = "Field `FMCWRP` writer - desc FMCWRP"]
pub type FmcwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDTRDP` reader - desc WDTRDP"]
pub type WdtrdpR = crate::BitReader;
#[doc = "Field `WDTRDP` writer - desc WDTRDP"]
pub type WdtrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDTWRP` reader - desc WDTWRP"]
pub type WdtwrpR = crate::BitReader;
#[doc = "Field `WDTWRP` writer - desc WDTWRP"]
pub type WdtwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWDTRDP` reader - desc SWDTRDP"]
pub type SwdtrdpR = crate::BitReader;
#[doc = "Field `SWDTRDP` writer - desc SWDTRDP"]
pub type SwdtrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWDTWRP` reader - desc SWDTWRP"]
pub type SwdtwrpR = crate::BitReader;
#[doc = "Field `SWDTWRP` writer - desc SWDTWRP"]
pub type SwdtwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BKSRAMRDP` reader - desc BKSRAMRDP"]
pub type BksramrdpR = crate::BitReader;
#[doc = "Field `BKSRAMRDP` writer - desc BKSRAMRDP"]
pub type BksramrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BKSRAMWRP` reader - desc BKSRAMWRP"]
pub type BksramwrpR = crate::BitReader;
#[doc = "Field `BKSRAMWRP` writer - desc BKSRAMWRP"]
pub type BksramwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RTCRDP` reader - desc RTCRDP"]
pub type RtcrdpR = crate::BitReader;
#[doc = "Field `RTCRDP` writer - desc RTCRDP"]
pub type RtcrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RTCWRP` reader - desc RTCWRP"]
pub type RtcwrpR = crate::BitReader;
#[doc = "Field `RTCWRP` writer - desc RTCWRP"]
pub type RtcwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DMPURDP` reader - desc DMPURDP"]
pub type DmpurdpR = crate::BitReader;
#[doc = "Field `DMPURDP` writer - desc DMPURDP"]
pub type DmpurdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DMPUWRP` reader - desc DMPUWRP"]
pub type DmpuwrpR = crate::BitReader;
#[doc = "Field `DMPUWRP` writer - desc DMPUWRP"]
pub type DmpuwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SRAMCRDP` reader - desc SRAMCRDP"]
pub type SramcrdpR = crate::BitReader;
#[doc = "Field `SRAMCRDP` writer - desc SRAMCRDP"]
pub type SramcrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SRAMCWRP` reader - desc SRAMCWRP"]
pub type SramcwrpR = crate::BitReader;
#[doc = "Field `SRAMCWRP` writer - desc SRAMCWRP"]
pub type SramcwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTCRDP` reader - desc INTCRDP"]
pub type IntcrdpR = crate::BitReader;
#[doc = "Field `INTCRDP` writer - desc INTCRDP"]
pub type IntcrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTCWRP` reader - desc INTCWRP"]
pub type IntcwrpR = crate::BitReader;
#[doc = "Field `INTCWRP` writer - desc INTCWRP"]
pub type IntcwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SYSCRDP` reader - desc SYSCRDP"]
pub type SyscrdpR = crate::BitReader;
#[doc = "Field `SYSCRDP` writer - desc SYSCRDP"]
pub type SyscrdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SYSCWRP` reader - desc SYSCWRP"]
pub type SyscwrpR = crate::BitReader;
#[doc = "Field `SYSCWRP` writer - desc SYSCWRP"]
pub type SyscwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MSTPRDP` reader - desc MSTPRDP"]
pub type MstprdpR = crate::BitReader;
#[doc = "Field `MSTPRDP` writer - desc MSTPRDP"]
pub type MstprdpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MSTPWRP` reader - desc MSTPWRP"]
pub type MstpwrpR = crate::BitReader;
#[doc = "Field `MSTPWRP` writer - desc MSTPWRP"]
pub type MstpwrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BUSERRE` reader - desc BUSERRE"]
pub type BuserreR = crate::BitReader;
#[doc = "Field `BUSERRE` writer - desc BUSERRE"]
pub type BuserreW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - desc AESRDP"]
    #[inline(always)]
    pub fn aesrdp(&self) -> AesrdpR {
        AesrdpR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - desc AESWRP"]
    #[inline(always)]
    pub fn aeswrp(&self) -> AeswrpR {
        AeswrpR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - desc HASHRDP"]
    #[inline(always)]
    pub fn hashrdp(&self) -> HashrdpR {
        HashrdpR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - desc HASHWRP"]
    #[inline(always)]
    pub fn hashwrp(&self) -> HashwrpR {
        HashwrpR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - desc TRNGRDP"]
    #[inline(always)]
    pub fn trngrdp(&self) -> TrngrdpR {
        TrngrdpR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - desc TRNGWRP"]
    #[inline(always)]
    pub fn trngwrp(&self) -> TrngwrpR {
        TrngwrpR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - desc CRCRDP"]
    #[inline(always)]
    pub fn crcrdp(&self) -> CrcrdpR {
        CrcrdpR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - desc CRCWRP"]
    #[inline(always)]
    pub fn crcwrp(&self) -> CrcwrpR {
        CrcwrpR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - desc FMCRDP"]
    #[inline(always)]
    pub fn fmcrdp(&self) -> FmcrdpR {
        FmcrdpR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - desc FMCWRP"]
    #[inline(always)]
    pub fn fmcwrp(&self) -> FmcwrpR {
        FmcwrpR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - desc WDTRDP"]
    #[inline(always)]
    pub fn wdtrdp(&self) -> WdtrdpR {
        WdtrdpR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - desc WDTWRP"]
    #[inline(always)]
    pub fn wdtwrp(&self) -> WdtwrpR {
        WdtwrpR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - desc SWDTRDP"]
    #[inline(always)]
    pub fn swdtrdp(&self) -> SwdtrdpR {
        SwdtrdpR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - desc SWDTWRP"]
    #[inline(always)]
    pub fn swdtwrp(&self) -> SwdtwrpR {
        SwdtwrpR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - desc BKSRAMRDP"]
    #[inline(always)]
    pub fn bksramrdp(&self) -> BksramrdpR {
        BksramrdpR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - desc BKSRAMWRP"]
    #[inline(always)]
    pub fn bksramwrp(&self) -> BksramwrpR {
        BksramwrpR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - desc RTCRDP"]
    #[inline(always)]
    pub fn rtcrdp(&self) -> RtcrdpR {
        RtcrdpR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - desc RTCWRP"]
    #[inline(always)]
    pub fn rtcwrp(&self) -> RtcwrpR {
        RtcwrpR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - desc DMPURDP"]
    #[inline(always)]
    pub fn dmpurdp(&self) -> DmpurdpR {
        DmpurdpR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - desc DMPUWRP"]
    #[inline(always)]
    pub fn dmpuwrp(&self) -> DmpuwrpR {
        DmpuwrpR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - desc SRAMCRDP"]
    #[inline(always)]
    pub fn sramcrdp(&self) -> SramcrdpR {
        SramcrdpR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - desc SRAMCWRP"]
    #[inline(always)]
    pub fn sramcwrp(&self) -> SramcwrpR {
        SramcwrpR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - desc INTCRDP"]
    #[inline(always)]
    pub fn intcrdp(&self) -> IntcrdpR {
        IntcrdpR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - desc INTCWRP"]
    #[inline(always)]
    pub fn intcwrp(&self) -> IntcwrpR {
        IntcwrpR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - desc SYSCRDP"]
    #[inline(always)]
    pub fn syscrdp(&self) -> SyscrdpR {
        SyscrdpR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - desc SYSCWRP"]
    #[inline(always)]
    pub fn syscwrp(&self) -> SyscwrpR {
        SyscwrpR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - desc MSTPRDP"]
    #[inline(always)]
    pub fn mstprdp(&self) -> MstprdpR {
        MstprdpR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - desc MSTPWRP"]
    #[inline(always)]
    pub fn mstpwrp(&self) -> MstpwrpR {
        MstpwrpR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 31 - desc BUSERRE"]
    #[inline(always)]
    pub fn buserre(&self) -> BuserreR {
        BuserreR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - desc AESRDP"]
    #[inline(always)]
    pub fn aesrdp(&mut self) -> AesrdpW<'_, MpuIpprSpec> {
        AesrdpW::new(self, 0)
    }
    #[doc = "Bit 1 - desc AESWRP"]
    #[inline(always)]
    pub fn aeswrp(&mut self) -> AeswrpW<'_, MpuIpprSpec> {
        AeswrpW::new(self, 1)
    }
    #[doc = "Bit 2 - desc HASHRDP"]
    #[inline(always)]
    pub fn hashrdp(&mut self) -> HashrdpW<'_, MpuIpprSpec> {
        HashrdpW::new(self, 2)
    }
    #[doc = "Bit 3 - desc HASHWRP"]
    #[inline(always)]
    pub fn hashwrp(&mut self) -> HashwrpW<'_, MpuIpprSpec> {
        HashwrpW::new(self, 3)
    }
    #[doc = "Bit 4 - desc TRNGRDP"]
    #[inline(always)]
    pub fn trngrdp(&mut self) -> TrngrdpW<'_, MpuIpprSpec> {
        TrngrdpW::new(self, 4)
    }
    #[doc = "Bit 5 - desc TRNGWRP"]
    #[inline(always)]
    pub fn trngwrp(&mut self) -> TrngwrpW<'_, MpuIpprSpec> {
        TrngwrpW::new(self, 5)
    }
    #[doc = "Bit 6 - desc CRCRDP"]
    #[inline(always)]
    pub fn crcrdp(&mut self) -> CrcrdpW<'_, MpuIpprSpec> {
        CrcrdpW::new(self, 6)
    }
    #[doc = "Bit 7 - desc CRCWRP"]
    #[inline(always)]
    pub fn crcwrp(&mut self) -> CrcwrpW<'_, MpuIpprSpec> {
        CrcwrpW::new(self, 7)
    }
    #[doc = "Bit 8 - desc FMCRDP"]
    #[inline(always)]
    pub fn fmcrdp(&mut self) -> FmcrdpW<'_, MpuIpprSpec> {
        FmcrdpW::new(self, 8)
    }
    #[doc = "Bit 9 - desc FMCWRP"]
    #[inline(always)]
    pub fn fmcwrp(&mut self) -> FmcwrpW<'_, MpuIpprSpec> {
        FmcwrpW::new(self, 9)
    }
    #[doc = "Bit 12 - desc WDTRDP"]
    #[inline(always)]
    pub fn wdtrdp(&mut self) -> WdtrdpW<'_, MpuIpprSpec> {
        WdtrdpW::new(self, 12)
    }
    #[doc = "Bit 13 - desc WDTWRP"]
    #[inline(always)]
    pub fn wdtwrp(&mut self) -> WdtwrpW<'_, MpuIpprSpec> {
        WdtwrpW::new(self, 13)
    }
    #[doc = "Bit 14 - desc SWDTRDP"]
    #[inline(always)]
    pub fn swdtrdp(&mut self) -> SwdtrdpW<'_, MpuIpprSpec> {
        SwdtrdpW::new(self, 14)
    }
    #[doc = "Bit 15 - desc SWDTWRP"]
    #[inline(always)]
    pub fn swdtwrp(&mut self) -> SwdtwrpW<'_, MpuIpprSpec> {
        SwdtwrpW::new(self, 15)
    }
    #[doc = "Bit 16 - desc BKSRAMRDP"]
    #[inline(always)]
    pub fn bksramrdp(&mut self) -> BksramrdpW<'_, MpuIpprSpec> {
        BksramrdpW::new(self, 16)
    }
    #[doc = "Bit 17 - desc BKSRAMWRP"]
    #[inline(always)]
    pub fn bksramwrp(&mut self) -> BksramwrpW<'_, MpuIpprSpec> {
        BksramwrpW::new(self, 17)
    }
    #[doc = "Bit 18 - desc RTCRDP"]
    #[inline(always)]
    pub fn rtcrdp(&mut self) -> RtcrdpW<'_, MpuIpprSpec> {
        RtcrdpW::new(self, 18)
    }
    #[doc = "Bit 19 - desc RTCWRP"]
    #[inline(always)]
    pub fn rtcwrp(&mut self) -> RtcwrpW<'_, MpuIpprSpec> {
        RtcwrpW::new(self, 19)
    }
    #[doc = "Bit 20 - desc DMPURDP"]
    #[inline(always)]
    pub fn dmpurdp(&mut self) -> DmpurdpW<'_, MpuIpprSpec> {
        DmpurdpW::new(self, 20)
    }
    #[doc = "Bit 21 - desc DMPUWRP"]
    #[inline(always)]
    pub fn dmpuwrp(&mut self) -> DmpuwrpW<'_, MpuIpprSpec> {
        DmpuwrpW::new(self, 21)
    }
    #[doc = "Bit 22 - desc SRAMCRDP"]
    #[inline(always)]
    pub fn sramcrdp(&mut self) -> SramcrdpW<'_, MpuIpprSpec> {
        SramcrdpW::new(self, 22)
    }
    #[doc = "Bit 23 - desc SRAMCWRP"]
    #[inline(always)]
    pub fn sramcwrp(&mut self) -> SramcwrpW<'_, MpuIpprSpec> {
        SramcwrpW::new(self, 23)
    }
    #[doc = "Bit 24 - desc INTCRDP"]
    #[inline(always)]
    pub fn intcrdp(&mut self) -> IntcrdpW<'_, MpuIpprSpec> {
        IntcrdpW::new(self, 24)
    }
    #[doc = "Bit 25 - desc INTCWRP"]
    #[inline(always)]
    pub fn intcwrp(&mut self) -> IntcwrpW<'_, MpuIpprSpec> {
        IntcwrpW::new(self, 25)
    }
    #[doc = "Bit 26 - desc SYSCRDP"]
    #[inline(always)]
    pub fn syscrdp(&mut self) -> SyscrdpW<'_, MpuIpprSpec> {
        SyscrdpW::new(self, 26)
    }
    #[doc = "Bit 27 - desc SYSCWRP"]
    #[inline(always)]
    pub fn syscwrp(&mut self) -> SyscwrpW<'_, MpuIpprSpec> {
        SyscwrpW::new(self, 27)
    }
    #[doc = "Bit 28 - desc MSTPRDP"]
    #[inline(always)]
    pub fn mstprdp(&mut self) -> MstprdpW<'_, MpuIpprSpec> {
        MstprdpW::new(self, 28)
    }
    #[doc = "Bit 29 - desc MSTPWRP"]
    #[inline(always)]
    pub fn mstpwrp(&mut self) -> MstpwrpW<'_, MpuIpprSpec> {
        MstpwrpW::new(self, 29)
    }
    #[doc = "Bit 31 - desc BUSERRE"]
    #[inline(always)]
    pub fn buserre(&mut self) -> BuserreW<'_, MpuIpprSpec> {
        BuserreW::new(self, 31)
    }
}
#[doc = "desc MPU_IPPR\n\nYou can [`read`](crate::Reg::read) this register and get [`mpu_ippr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mpu_ippr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MpuIpprSpec;
impl crate::RegisterSpec for MpuIpprSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mpu_ippr::R`](R) reader structure"]
impl crate::Readable for MpuIpprSpec {}
#[doc = "`write(|w| ..)` method takes [`mpu_ippr::W`](W) writer structure"]
impl crate::Writable for MpuIpprSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MPU_IPPR to value 0"]
impl crate::Resettable for MpuIpprSpec {}
