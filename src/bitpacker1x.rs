use super::{BitPacker, UnsafeBitPacker};

const BLOCK_LEN: usize = 32;

mod scalar {
    use std::ptr::read_unaligned as load_unaligned;
    use std::ptr::write_unaligned as store_unaligned;

    use super::BLOCK_LEN;
    use crate::Available;

    type DataType = u32;

    fn set1(el: i32) -> DataType {
        el as u32
    }

    fn right_shift_32<const N: i32>(el: DataType) -> DataType {
        el >> N
    }

    fn left_shift_32<const N: i32>(el: DataType) -> DataType {
        el << N
    }

    fn op_or(left: DataType, right: DataType) -> DataType {
        left | right
    }

    fn op_and(left: DataType, right: DataType) -> DataType {
        left & right
    }

    fn or_collapse_to_u32(accumulator: DataType) -> u32 {
        accumulator
    }

    fn compute_delta(curr: DataType, prev: DataType) -> DataType {
        curr.wrapping_sub(prev)
    }

    fn integrate_delta(offset: DataType, delta: DataType) -> DataType {
        offset.wrapping_add(delta)
    }

    fn add(left: DataType, right: DataType) -> DataType {
        left.wrapping_add(right)
    }

    fn sub(left: DataType, right: DataType) -> DataType {
        left.wrapping_sub(right)
    }

    // The `cfg(any(debug, not(debug)))` is here to put an attribute that has no effect.
    //
    // For other bitpacker, we enable specific CPU instruction set, but for the
    // scalar bitpacker none is required.
    declare_bitpacker!(cfg(any(debug, not(debug))));

    impl Available for UnsafeBitPackerImpl {
        fn available() -> bool {
            true
        }
    }

    #[cfg(target_endian = "little")]
    #[inline]
    fn compress_8(decompressed: &[u32], compressed: &mut [u8]) -> usize {
        const NUM_BYTES: usize = BLOCK_LEN;
        assert_eq!(
            decompressed.len(),
            BLOCK_LEN,
            "Input block too small {}, (expected {})",
            decompressed.len(),
            BLOCK_LEN
        );
        assert!(
            compressed.len() >= NUM_BYTES,
            "Output array too small (numbits 8). {} < {}",
            compressed.len(),
            NUM_BYTES
        );
        let src: &[u32; BLOCK_LEN] = decompressed.try_into().unwrap();
        let dst: &mut [u8; NUM_BYTES] = (&mut compressed[..NUM_BYTES]).try_into().unwrap();
        for i in 0..BLOCK_LEN {
            dst[i] = src[i] as u8;
        }
        NUM_BYTES
    }

    #[cfg(target_endian = "little")]
    #[inline]
    fn compress_16(decompressed: &[u32], compressed: &mut [u8]) -> usize {
        const NUM_BYTES: usize = BLOCK_LEN * 2;
        assert_eq!(
            decompressed.len(),
            BLOCK_LEN,
            "Input block too small {}, (expected {})",
            decompressed.len(),
            BLOCK_LEN
        );
        assert!(
            compressed.len() >= NUM_BYTES,
            "Output array too small (numbits 16). {} < {}",
            compressed.len(),
            NUM_BYTES
        );
        let src: &[u32; BLOCK_LEN] = decompressed.try_into().unwrap();
        let dst = compressed.as_mut_ptr().cast::<u16>();
        // Safety: target is little-endian and `compressed.len() >= BLOCK_LEN * 2`.
        for i in 0..BLOCK_LEN {
            unsafe {
                dst.add(i).write_unaligned(src[i] as u16);
            }
        }
        NUM_BYTES
    }

    #[cfg(target_endian = "little")]
    #[inline]
    fn compress_32(decompressed: &[u32], compressed: &mut [u8]) -> usize {
        const NUM_BYTES: usize = BLOCK_LEN * 4;
        assert_eq!(
            decompressed.len(),
            BLOCK_LEN,
            "Input block too small {}, (expected {})",
            decompressed.len(),
            BLOCK_LEN
        );
        assert!(
            compressed.len() >= NUM_BYTES,
            "Output array too small (numbits 32). {} < {}",
            compressed.len(),
            NUM_BYTES
        );
        // Safety: target is little-endian and lengths are checked above.
        unsafe {
            std::ptr::copy_nonoverlapping(
                decompressed.as_ptr().cast::<u8>(),
                compressed.as_mut_ptr(),
                NUM_BYTES,
            );
        }
        NUM_BYTES
    }

    #[cfg(target_endian = "little")]
    #[inline]
    fn decompress_8(compressed: &[u8], decompressed: &mut [u32]) -> usize {
        const NUM_BYTES: usize = BLOCK_LEN;
        assert!(
            compressed.len() >= NUM_BYTES,
            "Compressed array seems too small. ({} < {}) ",
            compressed.len(),
            NUM_BYTES
        );
        let src: &[u8; NUM_BYTES] = compressed[..NUM_BYTES].try_into().unwrap();
        let dst: &mut [u32; BLOCK_LEN] = (&mut decompressed[..BLOCK_LEN]).try_into().unwrap();
        for i in 0..BLOCK_LEN {
            dst[i] = u32::from(src[i]);
        }
        NUM_BYTES
    }

    #[cfg(target_endian = "little")]
    #[inline]
    fn decompress_16(compressed: &[u8], decompressed: &mut [u32]) -> usize {
        const NUM_BYTES: usize = BLOCK_LEN * 2;
        assert!(
            compressed.len() >= NUM_BYTES,
            "Compressed array seems too small. ({} < {}) ",
            compressed.len(),
            NUM_BYTES
        );
        let src = compressed.as_ptr().cast::<u16>();
        let dst: &mut [u32; BLOCK_LEN] = (&mut decompressed[..BLOCK_LEN]).try_into().unwrap();
        // Safety: target is little-endian and `compressed.len() >= BLOCK_LEN * 2`.
        for i in 0..BLOCK_LEN {
            dst[i] = u32::from(unsafe { src.add(i).read_unaligned() });
        }
        NUM_BYTES
    }

    #[cfg(target_endian = "little")]
    #[inline]
    fn decompress_32(compressed: &[u8], decompressed: &mut [u32]) -> usize {
        const NUM_BYTES: usize = BLOCK_LEN * 4;
        assert!(
            compressed.len() >= NUM_BYTES,
            "Compressed array seems too small. ({} < {}) ",
            compressed.len(),
            NUM_BYTES
        );
        // Safety: target is little-endian and lengths are checked above.
        unsafe {
            std::ptr::copy_nonoverlapping(
                compressed.as_ptr(),
                decompressed.as_mut_ptr().cast::<u8>(),
                NUM_BYTES,
            );
        }
        NUM_BYTES
    }

    #[cfg(target_endian = "little")]
    #[inline(always)]
    pub(super) unsafe fn compress_1x(
        decompressed: &[u32],
        compressed: &mut [u8],
        num_bits: u8,
    ) -> usize {
        match num_bits {
            0 => 0,
            1 => pack_unpack_with_bits_1::pack(decompressed, compressed, NoDelta),
            2 => pack_unpack_with_bits_2::pack(decompressed, compressed, NoDelta),
            3 => pack_unpack_with_bits_3::pack(decompressed, compressed, NoDelta),
            4 => pack_unpack_with_bits_4::pack(decompressed, compressed, NoDelta),
            5 => pack_unpack_with_bits_5::pack(decompressed, compressed, NoDelta),
            6 => pack_unpack_with_bits_6::pack(decompressed, compressed, NoDelta),
            7 => pack_unpack_with_bits_7::pack(decompressed, compressed, NoDelta),
            8 => compress_8(decompressed, compressed),
            9 => pack_unpack_with_bits_9::pack(decompressed, compressed, NoDelta),
            10 => pack_unpack_with_bits_10::pack(decompressed, compressed, NoDelta),
            11 => pack_unpack_with_bits_11::pack(decompressed, compressed, NoDelta),
            12 => pack_unpack_with_bits_12::pack(decompressed, compressed, NoDelta),
            13 => pack_unpack_with_bits_13::pack(decompressed, compressed, NoDelta),
            14 => pack_unpack_with_bits_14::pack(decompressed, compressed, NoDelta),
            15 => pack_unpack_with_bits_15::pack(decompressed, compressed, NoDelta),
            16 => compress_16(decompressed, compressed),
            17 => pack_unpack_with_bits_17::pack(decompressed, compressed, NoDelta),
            18 => pack_unpack_with_bits_18::pack(decompressed, compressed, NoDelta),
            19 => pack_unpack_with_bits_19::pack(decompressed, compressed, NoDelta),
            20 => pack_unpack_with_bits_20::pack(decompressed, compressed, NoDelta),
            21 => pack_unpack_with_bits_21::pack(decompressed, compressed, NoDelta),
            22 => pack_unpack_with_bits_22::pack(decompressed, compressed, NoDelta),
            23 => pack_unpack_with_bits_23::pack(decompressed, compressed, NoDelta),
            24 => pack_unpack_with_bits_24::pack(decompressed, compressed, NoDelta),
            25 => pack_unpack_with_bits_25::pack(decompressed, compressed, NoDelta),
            26 => pack_unpack_with_bits_26::pack(decompressed, compressed, NoDelta),
            27 => pack_unpack_with_bits_27::pack(decompressed, compressed, NoDelta),
            28 => pack_unpack_with_bits_28::pack(decompressed, compressed, NoDelta),
            29 => pack_unpack_with_bits_29::pack(decompressed, compressed, NoDelta),
            30 => pack_unpack_with_bits_30::pack(decompressed, compressed, NoDelta),
            31 => pack_unpack_with_bits_31::pack(decompressed, compressed, NoDelta),
            32 => compress_32(decompressed, compressed),
            _ => {
                panic!("Num bits must be <= 32. Was {}.", num_bits);
            }
        }
    }

    #[cfg(target_endian = "little")]
    #[inline(always)]
    pub(super) unsafe fn decompress_1x(
        compressed: &[u8],
        decompressed: &mut [u32],
        num_bits: u8,
    ) -> usize {
        assert!(
            decompressed.len() >= BLOCK_LEN,
            "The output array is not large enough : ({} >= {})",
            decompressed.len(),
            BLOCK_LEN
        );
        let output_ptr = decompressed.as_mut_ptr().cast::<DataType>();
        let output = Store::new(output_ptr);
        match num_bits {
            0 => {
                decompressed[..BLOCK_LEN].fill(0);
                0
            }
            1 => pack_unpack_with_bits_1::unpack(compressed, output),
            2 => pack_unpack_with_bits_2::unpack(compressed, output),
            3 => pack_unpack_with_bits_3::unpack(compressed, output),
            4 => pack_unpack_with_bits_4::unpack(compressed, output),
            5 => pack_unpack_with_bits_5::unpack(compressed, output),
            6 => pack_unpack_with_bits_6::unpack(compressed, output),
            7 => pack_unpack_with_bits_7::unpack(compressed, output),
            8 => decompress_8(compressed, decompressed),
            9 => pack_unpack_with_bits_9::unpack(compressed, output),
            10 => pack_unpack_with_bits_10::unpack(compressed, output),
            11 => pack_unpack_with_bits_11::unpack(compressed, output),
            12 => pack_unpack_with_bits_12::unpack(compressed, output),
            13 => pack_unpack_with_bits_13::unpack(compressed, output),
            14 => pack_unpack_with_bits_14::unpack(compressed, output),
            15 => pack_unpack_with_bits_15::unpack(compressed, output),
            16 => decompress_16(compressed, decompressed),
            17 => pack_unpack_with_bits_17::unpack(compressed, output),
            18 => pack_unpack_with_bits_18::unpack(compressed, output),
            19 => pack_unpack_with_bits_19::unpack(compressed, output),
            20 => pack_unpack_with_bits_20::unpack(compressed, output),
            21 => pack_unpack_with_bits_21::unpack(compressed, output),
            22 => pack_unpack_with_bits_22::unpack(compressed, output),
            23 => pack_unpack_with_bits_23::unpack(compressed, output),
            24 => pack_unpack_with_bits_24::unpack(compressed, output),
            25 => pack_unpack_with_bits_25::unpack(compressed, output),
            26 => pack_unpack_with_bits_26::unpack(compressed, output),
            27 => pack_unpack_with_bits_27::unpack(compressed, output),
            28 => pack_unpack_with_bits_28::unpack(compressed, output),
            29 => pack_unpack_with_bits_29::unpack(compressed, output),
            30 => pack_unpack_with_bits_30::unpack(compressed, output),
            31 => pack_unpack_with_bits_31::unpack(compressed, output),
            32 => decompress_32(compressed, decompressed),
            _ => {
                panic!("Num bits must be <= 32. Was {}.", num_bits);
            }
        }
    }
}

/// `BitPacker1x` is standard bitpacking : the integer representation over
/// `b` bits are simply concatenated one after the other.
///
/// One block must contain `32 integers`.
#[derive(Clone, Copy)]
pub struct BitPacker1x;

impl BitPacker for BitPacker1x {
    const BLOCK_LEN: usize = BLOCK_LEN;

    fn new() -> BitPacker1x {
        BitPacker1x
    }

    fn compress(&self, decompressed: &[u32], compressed: &mut [u8], num_bits: u8) -> usize {
        #[cfg(target_endian = "little")]
        unsafe {
            scalar::compress_1x(decompressed, compressed, num_bits)
        }
        #[cfg(not(target_endian = "little"))]
        unsafe {
            scalar::UnsafeBitPackerImpl::compress(decompressed, compressed, num_bits)
        }
    }

    fn compress_sorted(
        &self,
        initial: u32,
        decompressed: &[u32],
        compressed: &mut [u8],
        num_bits: u8,
    ) -> usize {
        unsafe {
            scalar::UnsafeBitPackerImpl::compress_sorted(
                initial,
                decompressed,
                compressed,
                num_bits,
            )
        }
    }

    fn compress_strictly_sorted(
        &self,
        initial: Option<u32>,
        decompressed: &[u32],
        compressed: &mut [u8],
        num_bits: u8,
    ) -> usize {
        unsafe {
            scalar::UnsafeBitPackerImpl::compress_strictly_sorted(
                initial,
                decompressed,
                compressed,
                num_bits,
            )
        }
    }

    fn decompress(&self, compressed: &[u8], decompressed: &mut [u32], num_bits: u8) -> usize {
        #[cfg(target_endian = "little")]
        unsafe {
            scalar::decompress_1x(compressed, decompressed, num_bits)
        }
        #[cfg(not(target_endian = "little"))]
        unsafe {
            scalar::UnsafeBitPackerImpl::decompress(compressed, decompressed, num_bits)
        }
    }

    fn decompress_sorted(
        &self,
        initial: u32,
        compressed: &[u8],
        decompressed: &mut [u32],
        num_bits: u8,
    ) -> usize {
        unsafe {
            scalar::UnsafeBitPackerImpl::decompress_sorted(
                initial,
                compressed,
                decompressed,
                num_bits,
            )
        }
    }

    fn decompress_strictly_sorted(
        &self,
        initial: Option<u32>,
        compressed: &[u8],
        decompressed: &mut [u32],
        num_bits: u8,
    ) -> usize {
        unsafe {
            scalar::UnsafeBitPackerImpl::decompress_strictly_sorted(
                initial,
                compressed,
                decompressed,
                num_bits,
            )
        }
    }

    fn num_bits(&self, decompressed: &[u32]) -> u8 {
        unsafe { scalar::UnsafeBitPackerImpl::num_bits(decompressed) }
    }

    fn num_bits_sorted(&self, initial: u32, decompressed: &[u32]) -> u8 {
        unsafe { scalar::UnsafeBitPackerImpl::num_bits_sorted(initial, decompressed) }
    }

    fn num_bits_strictly_sorted(&self, initial: Option<u32>, decompressed: &[u32]) -> u8 {
        unsafe { scalar::UnsafeBitPackerImpl::num_bits_strictly_sorted(initial, decompressed) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::generate_array;

    #[test]
    fn test_bitpacker1x_matches_scalar_all_bit_widths() {
        let bp = BitPacker1x::new();
        for num_bits in 0u8..=32u8 {
            let values = generate_array(BLOCK_LEN, num_bits);
            let num_bytes = BLOCK_LEN * (num_bits as usize) / 8;

            // Test with exact-sized, oversized, and unaligned byte-offset buffers (with sentinels).
            for offset in 0..4usize {
                for extra in [0usize, 1, 7, 32] {
                    let mut compressed_fast = vec![0xAAu8; offset + num_bytes + extra];
                    let mut compressed_scalar = vec![0xAAu8; offset + num_bytes + extra];

                    let fast_len = bp.compress(&values, &mut compressed_fast[offset..], num_bits);
                    let scalar_len = unsafe {
                        scalar::UnsafeBitPackerImpl::compress(
                            &values,
                            &mut compressed_scalar[offset..],
                            num_bits,
                        )
                    };
                    assert_eq!(fast_len, num_bytes);
                    assert_eq!(fast_len, scalar_len);
                    assert_eq!(
                        compressed_fast, compressed_scalar,
                        "compress mismatch for num_bits={num_bits} offset={offset} extra={extra}"
                    );

                    let mut decompressed_fast = vec![0xDEAD_BEEFu32; BLOCK_LEN + extra];
                    let mut decompressed_scalar = vec![0xDEAD_BEEFu32; BLOCK_LEN + extra];

                    let fast_read =
                        bp.decompress(&compressed_fast[offset..], &mut decompressed_fast, num_bits);
                    let scalar_read = unsafe {
                        scalar::UnsafeBitPackerImpl::decompress(
                            &compressed_scalar[offset..],
                            &mut decompressed_scalar,
                            num_bits,
                        )
                    };
                    assert_eq!(fast_read, num_bytes);
                    assert_eq!(fast_read, scalar_read);
                    assert_eq!(
                        decompressed_fast, decompressed_scalar,
                        "decompress mismatch for num_bits={num_bits} offset={offset} extra={extra}"
                    );
                    assert_eq!(&decompressed_fast[..BLOCK_LEN], &values[..]);
                }
            }
        }
    }

    #[test]
    #[should_panic]
    fn test_decompress_8_compressed_too_short() {
        let compressed = [0u8; BLOCK_LEN - 1];
        let mut out = [0u32; BLOCK_LEN];
        BitPacker1x.decompress(&compressed, &mut out, 8);
    }

    #[test]
    #[should_panic]
    fn test_decompress_16_compressed_too_short() {
        let compressed = [0u8; BLOCK_LEN * 2 - 1];
        let mut out = [0u32; BLOCK_LEN];
        BitPacker1x.decompress(&compressed, &mut out, 16);
    }

    #[test]
    #[should_panic]
    fn test_decompress_32_compressed_too_short() {
        let compressed = [0u8; BLOCK_LEN * 4 - 1];
        let mut out = [0u32; BLOCK_LEN];
        BitPacker1x.decompress(&compressed, &mut out, 32);
    }

    #[test]
    #[should_panic]
    fn test_decompress_8_output_too_short() {
        let compressed = [0u8; BLOCK_LEN];
        let mut out = [0u32; BLOCK_LEN - 1];
        BitPacker1x.decompress(&compressed, &mut out, 8);
    }

    #[test]
    #[should_panic]
    fn test_compress_8_input_wrong_len() {
        let input = [0u32; BLOCK_LEN + 1];
        let mut out = [0u8; BLOCK_LEN];
        BitPacker1x.compress(&input, &mut out, 8);
    }

    #[test]
    #[should_panic]
    fn test_compress_16_output_too_short() {
        let input = [0u32; BLOCK_LEN];
        let mut out = [0u8; BLOCK_LEN * 2 - 1];
        BitPacker1x.compress(&input, &mut out, 16);
    }
}
