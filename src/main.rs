use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("example.torrent").unwrap();
    let mut i = 0;

    let x = parse(&data, &mut i);
    println!("{}", x);
}

