fn main() {
    let x = u32::from_be_bytes([0, 0, 4, 33]);
    println!("{x}");
}
