pub trait Hex {
    fn hex(&self) -> String;
}

impl Hex for [u8; 20] {
    fn hex(&self) -> String {
        self.iter().map(|b| format!("{:02x}", b)).collect::<String>()
    }
}
