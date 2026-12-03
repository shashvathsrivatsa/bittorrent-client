use crate::*;

// ——— Peer ———————————————————————————————————————————————————————————————————————————————————————————————————————————

pub fn peer_protocol(peer: SocketAddr, info_hash: &[u8], peer_id: &[u8]) -> Result<(), std::io::Error> {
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
    println!("Sent handshake");

    // Handshake - receive
    let mut buf = [0u8; 32_768];
    let mut n = stream.read(&mut buf)?;

    let clean_buf = |n: &mut usize, buf: &mut [u8], used_bytes: usize| {
        (used_bytes..*n).for_each(|i| buf[i - used_bytes] = buf[i]);
        *n -= used_bytes;
    };

    while n < 68 {
        n += stream.read(&mut buf[n..])?;
    }

    let info_hash_recv: &[u8] = &buf[28..48];
    if info_hash_recv != info_hash { panic!("Malformed peer handshake response"); }

    println!("Handshake successful");
    clean_buf(&mut n, &mut buf, 68);

    // Message
    loop { 
        while n < 4 {
            n += stream.read(&mut buf[n..])?;
        }

        let msg_length = u32::from_be_bytes(buf[0..4].try_into().unwrap()) as usize;

        while n < 4 + msg_length as usize {
            n += stream.read(&mut buf[n..])?;
        }

        let msg_type = buf[4];
        let msg = &buf[5..(4 + msg_length)];

        match msg_type {
            1 => {
                println!("Unchoked");
                clean_buf(&mut n, &mut buf, 4 + msg_length);
            }
            4 => {
                let piece_index = u32::from_be_bytes(msg.try_into().unwrap());
                println!("Have: {}", piece_index.separate_with_commas());
                clean_buf(&mut n, &mut buf, 4 + msg_length); 
            }
            5 => {
                let bitfield = &msg;
                println!("Bitfield received ({} bits)", (bitfield.len() * 8).separate_with_commas());

                // later only send interest if peer has something you don't have
                let mut req: Vec<u8> = Vec::new();
                req.extend_from_slice(&1u32.to_be_bytes());  // msg_length
                req.extend_from_slice(&2u8.to_be_bytes());   // msg_type - interested
                stream.write_all(&req).unwrap();
                println!("Sent interest");

                clean_buf(&mut n, &mut buf, 4 + msg_length);
            }
            _ => {
                println!("{:?}", &buf[..n]);
                panic!("Unknown message type: {}", msg_type)
            }
        };
    }
}
