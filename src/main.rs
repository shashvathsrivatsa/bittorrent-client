use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("example.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    let torrent = Torrent::from_bencode_value(&parsed);

    let info_hash: [u8; 20] = get_info_hash(&data);
    let peer_id: [u8; 20] = Sha1::digest("yoooo").into();

    tracker(&torrent, &info_hash, &peer_id);
}

fn tracker(torrent: &Torrent, info_hash: &[u8], peer_id: &[u8]) {

    // Connect
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    let announce_host = &torrent.announce[6..].split('/').next().unwrap();
    let announce_ip: SocketAddr = announce_host.to_socket_addrs().unwrap().next().unwrap();
    let transction_id = rand::random::<u32>().to_be_bytes();
    println!("{}", announce_ip.geolocation());

    let mut req: Vec<u8> = Vec::new();
    req.extend_from_slice(&0x41727101980u64.to_be_bytes());  // protocol_id: magic constant
    req.extend_from_slice(&0i32.to_be_bytes());              // action: connect
    req.extend_from_slice(&transction_id);                   // transaction_id

    socket.send_to(&req, announce_ip).unwrap();
    let mut resp = [0u8; 1024];
    let (len, _) = socket.recv_from(&mut resp).unwrap();
    let connection_id: [u8; 8] = resp[8..len].try_into().unwrap();

    // Announce
    let mut req: Vec<u8> = Vec::new();
    req.extend_from_slice(&connection_id);                        // connection_id
    req.extend_from_slice(&1i32.to_be_bytes());                   // action: announce
    req.extend_from_slice(&transction_id);                        // transction_id
    req.extend_from_slice(info_hash);                             // info_hash
    req.extend_from_slice(peer_id);                               // peer_id
    req.extend_from_slice(&0i64.to_be_bytes());                   // downloaded
    req.extend_from_slice(&torrent.length.to_be_bytes());         // left
    req.extend_from_slice(&0i64.to_be_bytes());                   // uploaded
    req.extend_from_slice(&2i32.to_be_bytes());                   // event: started
    req.extend_from_slice(&0i32.to_be_bytes());                   // IP address
    req.extend_from_slice(&rand::random::<u32>().to_be_bytes());  // key
    req.extend_from_slice(&(-1i32).to_be_bytes());                // num_want
    req.extend_from_slice(&6881u16.to_be_bytes());                // port

    socket.send_to(&req, announce_ip).unwrap();
    let mut resp = [0u8; 1024];
    let (len, _) = socket.recv_from(&mut resp).unwrap();
    let resp = &resp[..len];
    println!("{:?}", resp);
}

