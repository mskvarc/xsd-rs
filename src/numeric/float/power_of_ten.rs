//! The powers of ten as binary numbers of 128 bits.

/// The largest exponent of a power in the table, and the smallest one without its sign.
const LARGEST: i32 = 325;

/// The number of powers in the table.
const COUNT: usize = 651;

/// 2^64, the first number that a word does not hold.
const WORD_END: u128 = 1 << 64;

/// The number of powers from one of those in [`COARSE`] to the next. 5^27 is the last power of five that fits 64 bits.
const STEP: usize = 27;

/// 10^e / 2^x for every 27th exponent e from -351 to 324, where the power of two brings the number between 2^127 and 2^128.
/// Each is rounded down.
const COARSE: [u128; 26] = [
    0x8049_A4AC_0C58_11AE_205B_896D_777D_6278,
    0xCF42_894A_5DCE_35EA_5206_4CAC_8286_75B9,
    0xA76C_5823_38ED_2621_AF2A_F2B8_0AF6_F24E,
    0x873E_4F75_E222_4E68_5A77_44A6_E804_A291,
    0xDA7F_5BF5_9096_6848_AF39_A475_506A_899E,
    0xB080_392C_C434_9DEC_BD8D_794D_96AA_CFB3,
    0x8E93_8662_882A_F53E_547E_B47B_7282_EE9C,
    0xE658_29B3_046B_0AFA_0CB4_A5A3_112A_5112,
    0xBA12_1A46_50E4_DDEB_92F3_4D62_616C_E413,
    0x964E_858C_91BA_2655_3A6A_07F8_D510_F86F,
    0xF2D5_6790_AB41_C2A2_FAE2_7299_423F_B9C3,
    0xC428_D05A_A475_1E4C_AA97_E14C_3C26_B886,
    0x9E74_D1B7_91E0_7E48_775E_A264_CF55_347D,
    0x8000_0000_0000_0000_0000_0000_0000_0000,
    0xCECB_8F27_F420_0F3A_0000_0000_0000_0000,
    0xA70C_3C40_A64E_6C51_9990_90B6_5F67_D924,
    0x86F0_AC99_B4E8_DAFD_69A0_28BB_3DED_71A3,
    0xDA01_EE64_1A70_8DE9_E80E_6F48_20CC_9495,
    0xB01A_E745_B101_E9E4_5EC0_5DCF_F72E_7F8F,
    0x8E41_ADE9_FBEB_C27D_1458_8F13_BE84_7307,
    0xE5D3_EF28_2A24_2E81_8F16_68C8_A86D_A5FA,
    0xB9A7_4A06_37CE_2EE1_6D95_3E2B_D717_3692,
    0x95F8_3D0A_1FB6_9CD9_4ABD_AF10_1564_F98E,
    0xF24A_01A7_3CF2_DCCF_BC63_3B39_673C_8CEC,
    0xC3B8_3581_09E8_4F07_0A86_2F80_EC47_00C8,
    0x9E19_DB92_B4E3_1BA9_6C07_A2C2_6A83_46D1,
];

/// A power of ten as `significand` * 2^(`exponent` - 127), for a significand of 128 bits whose highest bit is set.
///
/// The power itself lies less than [`ERROR`](PowerOfTen::ERROR) units of the last bit above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PowerOfTen {
    /// The upper half of the significand.
    pub(super) high: u64,
    /// The lower half of the significand.
    low: u64,
    /// The exponent of the largest power of two up to the power of ten.
    pub(super) exponent: i32,
}

/// The two halves of the significands of 10^-325 to 10^325, the upper one first.
static SIGNIFICANDS: [(u64, u64); COUNT] = significands();

/// Calculates [`SIGNIFICANDS`], each from one of [`COARSE`] and a power of five.
const fn significands() -> [(u64, u64); COUNT] {
    let mut all = [(0, 0); COUNT];
    // The table starts 26 powers behind the first one of `COARSE`, which is 10^-351.
    let mut index = 26;
    let mut rest = all.as_mut_slice();
    while let [first, others @ ..] = rest {
        if let [coarse, ..] = COARSE.as_slice().split_at(index / STEP).1 {
            *first = product(*coarse, index % STEP);
        }
        index += 1;
        rest = others;
    }
    all
}

/// The upper half and the lower half of the first number times 5^`fives`, with its highest bit in the same place.
const fn product(coarse: u128, fives: usize) -> (u64, u64) {
    let mut five = 1_u64;
    let mut count = 0;
    while count < fives {
        five *= 5;
        count += 1;
    }
    five <<= five.leading_zeros();
    let five = five as u128;
    let low = coarse % WORD_END * five;
    let product = (coarse >> 64) * five + (low >> 64);
    // The product of two numbers with their highest bits set has it there or one place below.
    let significand = if product >> 127 == 1 { product } else { product << 1 | low >> 63 & 1 };
    ((significand >> 64) as u64, (significand & (WORD_END - 1)) as u64)
}

impl PowerOfTen {
    /// How far a power can lie above its significand, in units of the last bit.
    pub(super) const ERROR: u64 = 3;

    /// 10^`exponent`. `None` for a power that no finite value of 64 bits needs.
    #[inline]
    pub(super) fn of(exponent: i32) -> Option<PowerOfTen> {
        let (high, low) = *SIGNIFICANDS.get(usize::try_from(exponent + LARGEST).ok()?)?;
        Some(PowerOfTen {
            high,
            low,
            // The factor is the logarithm of 10 for the base 2, close enough for every exponent of the table.
            exponent: (exponent * 217_707) >> 16,
        })
    }

    /// The upper 128 bits of the product of the significand and a number of 64 bits, the upper half of them first.
    ///
    /// The product with the power itself lies less than [`ERROR`](PowerOfTen::ERROR) + 1 units of the last bit above it.
    #[inline]
    pub(super) fn times(self, number: u64) -> (u64, u64) {
        let (_, carry) = self.low.carrying_mul(number, 0);
        let (low, high) = self.high.carrying_mul(number, carry);
        (high, low)
    }
}

#[cfg(test)]
mod tests;
