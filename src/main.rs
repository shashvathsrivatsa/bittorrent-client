use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("example.torrent").unwrap();
    let x = parse(&data, &mut 0);
    println!("{}", x);
}

