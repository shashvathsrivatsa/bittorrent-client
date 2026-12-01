use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

fn main() {
    let data: Vec<u8> = std::fs::read("torrents/elden-ring.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    let torrent = Torrent::from_bencode_value(&parsed);

    let info_hash: [u8; 20] = get_info_hash(&data);
    let peer_id: [u8; 20] = Sha1::digest("yoooo").into();

    tracker(&torrent, &info_hash, &peer_id);
}

pub fn tracker(
    torrent: &Torrent,
    info_hash: &[u8],
    peer_id: &[u8],
) -> Vec<SocketAddr> {

    // Connect - send
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    socket.set_read_timeout(Some(Duration::from_secs(15))).unwrap();

    let announce_host = &torrent.announce[6..].split('/').next().unwrap();
    let announce_ip: SocketAddr = announce_host.to_socket_addrs().unwrap().next().unwrap();
    let transction_id = rand::random::<u32>().to_be_bytes();
    println!("{}", announce_ip.geolocation());

    let mut req: Vec<u8> = Vec::new();
    req.extend_from_slice(&0x41727101980u64.to_be_bytes());  // protocol_id: magic constant
    req.extend_from_slice(&0i32.to_be_bytes());              // action: connect
    req.extend_from_slice(&transction_id);                   // transaction_id
    socket.send_to(&req, announce_ip).unwrap();

    // Connect - receive
    let mut resp = [0u8; 1024];
    let (len, _) = socket.recv_from(&mut resp).unwrap();
    if len != 16 { panic!("Malformed connection response"); }
    let resp = &resp[0..len];

    let action_recv: [u8; 4] = resp[0..4].try_into().unwrap();
    if action_recv != 0i32.to_be_bytes() { panic!("Malformed connection response"); }
    let transction_id_recv: [u8; 4] = resp[4..8].try_into().unwrap();
    if transction_id_recv != transction_id { panic!("Malformed connection response"); }

    let connection_id: [u8; 8] = resp[8..16].try_into().unwrap();

    // Announce
    let length = match &torrent.content {
        FileType::SingleFile(length) => *length,
        FileType::MultiFile(files) => files.iter().map(|file| file.length).sum(),
    };

    let mut req: Vec<u8> = Vec::new();
    req.extend_from_slice(&connection_id);                        // connection_id
    req.extend_from_slice(&1i32.to_be_bytes());                   // action: announce
    req.extend_from_slice(&transction_id);                        // transction_id
    req.extend_from_slice(info_hash);                             // info_hash
    req.extend_from_slice(peer_id);                               // peer_id
    req.extend_from_slice(&0i64.to_be_bytes());                   // downloaded
    req.extend_from_slice(&length.to_be_bytes());                 // left
    req.extend_from_slice(&0i64.to_be_bytes());                   // uploaded
    req.extend_from_slice(&2i32.to_be_bytes());                   // event: started
    req.extend_from_slice(&0i32.to_be_bytes());                   // IP address
    req.extend_from_slice(&rand::random::<u32>().to_be_bytes());  // key
    req.extend_from_slice(&(-1i32).to_be_bytes());                // num_want
    req.extend_from_slice(&6881u16.to_be_bytes());                // port
    socket.send_to(&req, announce_ip).unwrap();

    let mut resp = [0u8; 2048];
    let (len, _) = socket.recv_from(&mut resp).unwrap();
    if len < 20 { panic!("Malformed announce response"); }
    let resp = &resp[..len];

    let action_recv: [u8; 4] = resp[0..4].try_into().unwrap();
    if action_recv != 1i32.to_be_bytes() { panic!("Malformed announce response"); }
    let transction_id_recv: [u8; 4] = resp[4..8].try_into().unwrap();
    if transction_id_recv != transction_id { panic!("Malformed announce response"); }

    let interval: [u8; 4] = resp[8..12].try_into().unwrap();
    let leechers: [u8; 4] = resp[12..16].try_into().unwrap();
    let seeders: [u8; 4] = resp[16..20].try_into().unwrap();

    let peers: Vec<SocketAddr> = resp[20..].chunks(6).map(|chunk| {
        let ip: [u8; 4] = chunk[0..4].try_into().unwrap();
        let port = u16::from_be_bytes(chunk[4..6].try_into().unwrap());
        SocketAddr::from((Ipv4Addr::from(ip), port))
    }).collect();

    println!("Interval: {}", u32::from_be_bytes(interval).separate_with_commas());
    println!("Leechers: {}", u32::from_be_bytes(leechers).separate_with_commas());
    println!("Seeders: {}", u32::from_be_bytes(seeders).separate_with_commas());

    peers
}

