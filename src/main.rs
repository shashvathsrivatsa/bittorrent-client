use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("torrents/movie.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    let json: serde_json::Value = serde_json::from_str(&format!("{parsed}")).unwrap();
    std::fs::write("torrent.json", serde_json::to_string_pretty(&json).unwrap()).unwrap();

    let torrent = Torrent::from_bencode_value(&parsed);
    println!("Total pieces: {}", torrent.piece_hashes.len());

    let info_hash: [u8; 20] = get_info_hash(&data);
    let peer_id: [u8; 20] = Sha1::digest("yoooo").into();

    // let mut peers = tracker(&torrent, &info_hash, &peer_id);
    // peers.shuffle(&mut thread_rng());

    // peers.into_iter().find(|&peer| {
    //     match peer_protocol(&torrent, peer, &info_hash, &peer_id) {
    //         Ok(_) => true,
    //         Err(_) => {
    //             println!("Peer down");
    //             false
    //         },
    //     }
    // });

    std::fs::remove_dir_all("pieces").ok();
    std::fs::create_dir_all("pieces").unwrap();    // move this into state creation when upgrade to async
    // peer_protocol(&torrent, "92.253.215.19:33337".parse().unwrap(), &info_hash, &peer_id).unwrap();
    peer_protocol(&torrent, "81.111.133.4:9133".parse().unwrap(), &info_hash, &peer_id).unwrap();

    println!();
}

