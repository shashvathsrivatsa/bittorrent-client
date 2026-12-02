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
    //     match talk_peer(peer, &info_hash, &peer_id) {
    //         Ok(_) => true,
    //         Err(_) => {
    //             println!("Peer down");
    //             false
    //         },
    //     }
    // });

    talk_peer("92.253.215.19:33337".parse().unwrap(), &info_hash, &peer_id).unwrap();

    println!();
}

pub fn talk_peer(peer: SocketAddr, info_hash: &[u8], peer_id: &[u8]) -> Result<(), std::io::Error> {
    println!();
    println!("Peer IP: {}", peer);
    println!("Peer location: {}", peer.geolocate());

    // Handshake - send
    let mut stream = TcpStream::connect_timeout(&peer, Duration::from_secs(5))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;

    let mut req: Vec<u8> = Vec::new();
    req.extend_from_slice(&19u8.to_be_bytes());               // length prefix
    req.extend_from_slice("BitTorrent protocol".as_bytes());  // protocol
    req.extend_from_slice(&0u64.to_be_bytes());               // buffer
    req.extend_from_slice(info_hash);                         // info_hash
    req.extend_from_slice(peer_id);                           // peer_id
    stream.write_all(&req).unwrap();

    // Handshake - receive
    let mut buf = [0u8; 32_768];
    let mut n = stream.read(&mut buf)?;

    while n < 68 {
        n += stream.read(&mut buf[n..])?;
    }

    let info_hash_recv: &[u8] = &buf[28..48];
    if info_hash_recv != info_hash { panic!("Malformed peer handshake response"); }

    (68..n).for_each(|i| buf[i - 68] = buf[i]);
    n -= 68;

    // Message
    loop { 
        while n < 4 {
            n += stream.read(&mut buf[n..])?;
        }

        let msg_length = u32::from_be_bytes(buf[0..4].try_into().unwrap());

        while n < 4 + msg_length as usize {
            n += stream.read(&mut buf[n..])?;
        }

        match buf[4] {
            5 => {
                let bitfield = &buf[5..n];
                println!("Bitfield received ({} bits)", (bitfield.len() * 8).separate_with_commas());

                // later only send interest if peer has something you don't have
                let mut req: Vec<u8> = Vec::new();
                req.extend_from_slice(&1u32.to_be_bytes());  // msg_length
                req.extend_from_slice(&2u8.to_be_bytes());   // msg_type - interested
                stream.write_all(&req).unwrap();

                n = 0;
            }
            _ => {
                println!("{:?}", &buf[..n]);
                panic!("Unknown message type")
            },
        };
    }
}

