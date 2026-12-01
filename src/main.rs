use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("example.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    let torrent = Torrent::from_bencode_value(&parsed);

    let info_hash = get_info_hash(&data);
    let peer_id: [u8; 20] = Sha1::digest("yoooo").into();

    println!("{}", parsed);
}

fn tracker(torrent: &Torrent) {

    // Open a UDP socket, send a datagram to the tracker's IP:port (resolve the hostname first)
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap(); // 0 = random port
    socket.send_to("yooooo".as_bytes(), "").unwrap();

    let mut resp = [0u8; 1024];
    let (len, src) = socket.recv_from(&mut resp).unwrap();
    let resp = &resp[..len];

    // Connect packet - 16 bytes: a fixed magic constant (0x41727101980), an action code (0 for connect), and a random transaction ID you pick

    // Tracker sends back a 16-byte response: action, your transaction ID (echoed, verify it matches), and a connection_id

    // Announce packet - a bigger payload (~98 bytes): the connection_id you just got, action 1 for announce, your transaction ID, your info hash, your peer ID, downloaded/left/uploaded byte counts, event (0 for "none"), your IP (0 to let tracker infer it), a key (random), num_want (-1 for default), and your listening port

    // Tracker responds with: action, transaction ID, an interval (how often to re-announce), leecher count, seeder count, then a list of peers - each one is 4 bytes IP + 2 bytes port, repeated
}

