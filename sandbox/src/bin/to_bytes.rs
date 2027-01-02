/// To handle `const ZH_BYTES: [u8; 6] = "中文".as_bytes().try_into().unwrap();`
/// that casues Rust to produce the error:
/// `TryInto` is not yet stable as a const trait
const fn to_bytes<const N: usize>(s: &str) -> [u8; N] {
    // copy_from_slice became stable in const contexts starting from Rust 1.87.0. <!-- Original copy logic --> can be simplified to:
    let mut dst = [0u8; N];
    dst.copy_from_slice(s.as_bytes());

    // <!-- Original copy logic -->
    // let src = s.as_bytes();
    // let mut dst = [0u8; N];
    // let mut i = 0;
    // while i < N {
    //     dst[i] = src[i];
    //     i += 1
    // }

    dst
}

fn main() {
    const ASCII_SRC: &str = "abc";
    println!("{:?}", to_bytes::<{ ASCII_SRC.len() }>(ASCII_SRC)); // [97, 98, 99]

    const ZH_SRC: &str = "中文"; // 3 bytes per Chinese character
    println!("{:?}", to_bytes::<{ ZH_SRC.len() }>(ZH_SRC)); // 228, 184, 173, 230, 150, 135]
}
