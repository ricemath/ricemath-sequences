//! Stateless C boundary for exact integer sequences.

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};

    fn text(bytes: &[c_char]) -> &str {
        assert!(bytes.contains(&0));
        // SAFETY: The slice contains a terminator and remains live for the returned borrow.
        unsafe { CStr::from_ptr(bytes.as_ptr()) }.to_str().unwrap()
    }

    #[test]
    fn totient_matches_fixture_inputs_and_core_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv").lines() {
            let mut cells = line.split(t);
            if cells.next() != Some("totient") { continue; }
            let n: u64 = cells.next().unwrap().parse().unwrap();
            if n == 0 { continue; }
            let mut out = 0;
            let mut detail = fault_of(&Error::Overflow { reason: "old" }, &[]).detail();
            // SAFETY: Both pointers refer to writable values of the required types.
            assert_eq!(unsafe { rm_sequences_totient(n, &raw mut out, &raw mut detail) }, 0);
            assert_eq!(out.to_ne_bytes(), ricemath_sequences::totient(n).unwrap().to_ne_bytes());
            assert_eq!(detail.code, 0);
            assert_eq!(detail.set, 0);
            assert_eq!(detail.expected, 0);
            assert_eq!(detail.found, 0);
            assert_eq!(detail.index, 0);
            assert_eq!(detail.expected_value.to_bits(), 0);
            assert_eq!(detail.found_value.to_bits(), 0);
            assert_eq!(detail.field, [0; 32]);
            assert_eq!(detail.reason, [0; 128]);
        }
    }

    #[test]
    fn errors_preserve_output_and_null_detail_preserves_code() {
        let mut out = 123;
        let mut detail = fault_of(&Error::Overflow { reason: "old" }, &[]).detail();
        // SAFETY: The output and detail are valid writable objects.
        let code = unsafe { rm_sequences_totient(0, &raw mut out, &raw mut detail) };
        assert_eq!(code, RM_SEQUENCES_INVALID_INPUT + 256);
        assert_eq!(detail.code, code);
        assert_eq!(text(&detail.field), "n");
        assert_eq!(text(&detail.reason), "must be positive");
        assert_eq!(out, 123);
        // SAFETY: The output is writable and a null detail is permitted.
        assert_eq!(unsafe { rm_sequences_totient(0, &raw mut out, ptr::null_mut()) }, code);
        assert_eq!(out, 123);
        // SAFETY: Null output is checked before dereference; detail is writable.
        let null_code = unsafe { rm_sequences_totient(0, ptr::null_mut(), &raw mut detail) };
        assert_eq!(null_code, RM_SEQUENCES_NULL_POINTER + 512);
        assert_eq!(text(&detail.field), "out");
        assert_eq!(text(&detail.reason), "the pointer is null");
        // SAFETY: Null output and null detail are checked before dereference.
        assert_eq!(unsafe { rm_sequences_totient(1, ptr::null_mut(), ptr::null_mut()) }, null_code);
    }

    #[test]
    fn detail_has_c_layout() {
        assert_eq!(size_of::<RmSequencesErrorDetail>(), 208);
        assert_eq!([offset_of!(RmSequencesErrorDetail, code), offset_of!(RmSequencesErrorDetail, set),
            offset_of!(RmSequencesErrorDetail, expected), offset_of!(RmSequencesErrorDetail, found),
            offset_of!(RmSequencesErrorDetail, index), offset_of!(RmSequencesErrorDetail, expected_value),
            offset_of!(RmSequencesErrorDetail, found_value), offset_of!(RmSequencesErrorDetail, field),
            offset_of!(RmSequencesErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
}
