use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("torrents/elden-ring.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    let torrent = Torrent::from_bencode_value(&parsed);

    let info_hash: [u8; 20] = get_info_hash(&data);
    let peer_id: [u8; 20] = Sha1::digest("yoooo").into();

    // let mut peers = tracker(&torrent, &info_hash, &peer_id);
    // peers.shuffle(&mut thread_rng());
    // println!("{}", peers.len());

    // peers.into_iter().find(|&peer| {
    //     match peer_protocol(peer, &info_hash, &peer_id) {
    //         Ok(_) => true,
    //         Err(_) => {
    //             println!("Peer down");
    //             false
    //         },
    //     }
    // });

    peer_protocol("92.253.215.19:33337".parse().unwrap(), &info_hash, &peer_id).unwrap();

    println!();
}

