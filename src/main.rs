use bittorrent::*;

// ——— Main ———————————————————————————————————————————————————————————————————————————————————————————————————————————

#[tokio::main]
async fn main() {
    let data: Vec<u8> = std::fs::read("torrents/movie.torrent").unwrap();

    let parsed = parse(&data, &mut 0);
    let json: serde_json::Value = serde_json::from_str(&format!("{parsed}")).unwrap();
    std::fs::write("torrent.json", serde_json::to_string_pretty(&json).unwrap()).unwrap();

    let torrent = Torrent::from_bencode_value(&parsed);
    println!("Total pieces: {}", torrent.piece_hashes.len());

    let info_hash: [u8; 20] = get_info_hash(&data);
    let peer_id: [u8; 20] = Sha1::digest("yoooo").into();

    let mut peers = tracker(&torrent, &info_hash, &peer_id);

    // Find responding peers
    peers.shuffle(&mut thread_rng());
    let responding_peers = Arc::new(Mutex::new(HashSet::new()));
    println!();

    let handles: Vec<_> = peers.into_iter().map(|peer| {
        let responding_peers = responding_peers.clone();
        let info_hash = info_hash.clone();
        let peer_id = peer_id.clone();

        tokio::spawn(async move {
            match peer_discover(peer, &info_hash, &peer_id).await {
                Ok(_) => {
                    responding_peers.lock().unwrap().insert(peer.clone());
                },
                Err(_) => (),
            };
        })
    }).collect();

    futures::future::join_all(handles).await;

    let responding_peers = responding_peers.lock().unwrap();
    println!("Responding peers: {}", responding_peers.len());

    // Download pieces

    // std::fs::remove_dir_all("pieces").ok();
    // std::fs::create_dir_all("pieces").unwrap();    // move this into state creation when upgrade to async
    // // peer_protocol(&torrent, "92.253.215.19:33337".parse().unwrap(), &info_hash, &peer_id).unwrap();
    // peer_discover("84.40.91.167:6881".parse().unwrap(), &info_hash, &peer_id).await.unwrap();

    println!();
}

async fn peer_discover(peer: SocketAddr, info_hash: &[u8], peer_id: &[u8]) -> Result<(), anyhow::Error> {
    let mut stream = timeout(Duration::from_secs(5), TcpStream::connect(peer)).await??;

    let mut req: Vec<u8> = Vec::new();
    req.extend_from_slice(&19u8.to_be_bytes());               // length prefix
    req.extend_from_slice("BitTorrent protocol".as_bytes());  // protocol
    req.extend_from_slice(&0u64.to_be_bytes());               // buffer
    req.extend_from_slice(info_hash);                         // info_hash
    req.extend_from_slice(peer_id);                           // peer_id
    stream.write_all(&req).await?;

    // Handshake - receive
    let mut buf = [0u8; 32_768];
    let mut n = timeout(Duration::from_secs(5), stream.read(&mut buf)).await??;

    while n < 68 {
        let read = timeout(Duration::from_secs(5), stream.read(&mut buf)).await??;
        if read == 0 { return Err(anyhow!("Connection closed")); }
        n += read;
    }

    let info_hash_recv: &[u8] = &buf[28..48];
    if info_hash_recv != info_hash { return Err(anyhow!("Malformed peer handshake response")); }

    println!("\x1b[0;32mHandshake successful\x1b[0m");
    Ok(())
}
