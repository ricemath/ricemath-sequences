//! Says whether this runner has an x86-64 processor level.
//!
//! Usage: `cpu <x86-64-v3|x86-64-v4>`. Exit 0: the runner has the level. Exit 3: the runner has
//! the level v3 but not v4 (build the archive, do not run it). Exit 1: the runner has no v3.
//! Exit 2: wrong argument.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    has_v3()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512cd")
        && std::arch::is_x86_feature_detected!("avx512dq")
        && std::arch::is_x86_feature_detected!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let code = match std::env::args().nth(1).as_deref() {
        Some("x86-64-v3") => i32::from(!has_v3()),
        Some("x86-64-v4") => {
            if !has_v3() {
                1
            } else if has_v4() {
                0
            } else {
                3
            }
        }
        _ => 2,
    };
    std::process::exit(code);
}
