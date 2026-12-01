use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("torrents/elden-ring.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    let torrent = Torrent::from_bencode_value(&parsed);

    let info_hash: [u8; 20] = get_info_hash(&data);
    let peer_id: [u8; 20] = Sha1::digest("yoooo").into();

    // let peers = tracker(&torrent, &info_hash, &peer_id);
    peer("24.135.80.63:6881".parse().unwrap());
}

pub fn peer(peer: SocketAddr) {

}

