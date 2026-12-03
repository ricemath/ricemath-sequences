//! Numbered WebAssembly calls with exact integer slots.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        let mut out = vec![1.0];
        assert!(call(0, &[], &mut out).is_err());
        assert!(out.is_empty());
        assert!(call(38, &[], &mut out).is_err());
        assert_eq!(rm_sequences_wasm_call(38), 100);
        assert_eq!(rm_sequences_wasm_result_len(), 0);
    }
}
