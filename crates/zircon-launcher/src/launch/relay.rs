//! Local loopback TCP relay that injects `\0ZIRCON:<slug>` into outbound
//! Minecraft `0x00` Handshake packets so path-routed servers (`mc.example.com/survival`)
//! work seamlessly over a single public port (`25565`) without wildcard DNS.

use std::io;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

/// Spawns a local TCP relay on `127.0.0.1:0` forwarding to `(target_host, target_port)`
/// and tagging every Minecraft `0x00` Handshake with `\0ZIRCON:<slug>`.
pub async fn start_handshake_tagging_relay(
    target_host: String,
    target_port: u16,
    slug: String,
) -> io::Result<(u16, JoinHandle<()>)> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let local_port = listener.local_addr()?.port();

    let handle = tokio::spawn(async move {
        loop {
            let Ok((client, _)) = listener.accept().await else {
                break;
            };
            let host = target_host.clone();
            let s = slug.clone();
            tokio::spawn(async move {
                let _ = handle_relayed_connection(client, &host, target_port, &s).await;
            });
        }
    });

    Ok((local_port, handle))
}

async fn handle_relayed_connection(
    mut client: TcpStream,
    target_host: &str,
    target_port: u16,
    slug: &str,
) -> io::Result<()> {
    let mut buf = Vec::with_capacity(1024);
    let mut tmp = [0u8; 1024];

    // Read until we have the full first handshake packet (or EOF)
    let rewritten = loop {
        let n = client.read(&mut tmp).await?;
        if n == 0 {
            if buf.is_empty() {
                return Ok(());
            }
            break buf;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pkt) = rewrite_handshake_with_slug(&buf, target_host, slug) {
            break pkt;
        }
        if buf.len() > 4096 {
            break buf;
        }
    };

    let mut upstream = TcpStream::connect((target_host, target_port)).await?;
    upstream.write_all(&rewritten).await?;
    let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
    Ok(())
}

fn read_varint(buf: &[u8], offset: usize) -> Option<(i32, usize)> {
    let mut value: i32 = 0;
    let mut bytes = 0;
    loop {
        let b = *buf.get(offset + bytes)?;
        if bytes >= 5 {
            return None;
        }
        value |= ((b & 0x7f) as i32) << (7 * bytes);
        bytes += 1;
        if (b & 0x80) == 0 {
            return Some((value, bytes));
        }
    }
}

fn push_varint(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Rewrites the `0x00` Handshake packet in `buf` so its `server_address`
/// becomes `<target_host>\0ZIRCON:<slug>` (preserving any trailing `\0FML2\0`
/// segments and trailing packets like `LoginStart`).
pub fn rewrite_handshake_with_slug(
    buf: &[u8],
    target_host: &str,
    slug: &str,
) -> Option<Vec<u8>> {
    let (length, len_bytes) = read_varint(buf, 0)?;
    if !(4..=1024).contains(&length) {
        return None;
    }
    let frame_end = len_bytes + length as usize;
    if buf.len() < frame_end {
        return None;
    }

    let mut offset = len_bytes;
    let (packet_id, b1) = read_varint(buf, offset)?;
    if packet_id != 0 {
        return None;
    }
    offset += b1;
    let (_proto, b2) = read_varint(buf, offset)?;
    offset += b2;
    let addr_len_offset = offset;
    let (addr_len, b3) = read_varint(buf, offset)?;
    offset += b3;
    let addr_end = offset + addr_len as usize;
    if addr_end > frame_end {
        return None;
    }

    let raw_addr = std::str::from_utf8(&buf[offset..addr_end]).ok()?;
    let mut segments = raw_addr.split('\0');
    let _orig_host = segments.next();
    let rest: Vec<&str> = segments
        .filter(|s| !s.starts_with("ZIRCON:") && !s.starts_with("zircon:"))
        .collect();

    let mut new_addr = format!("{target_host}\0ZIRCON:{slug}");
    if !rest.is_empty() {
        new_addr.push('\0');
        new_addr.push_str(&rest.join("\0"));
    }

    let mut inner = Vec::with_capacity(frame_end + slug.len() + target_host.len() + 16);
    inner.extend_from_slice(&buf[len_bytes..addr_len_offset]);
    push_varint(&mut inner, new_addr.len() as u32);
    inner.extend_from_slice(new_addr.as_bytes());
    inner.extend_from_slice(&buf[addr_end..frame_end]);

    let mut out = Vec::with_capacity(inner.len() + 5 + (buf.len() - frame_end));
    push_varint(&mut out, inner.len() as u32);
    out.extend_from_slice(&inner);
    out.extend_from_slice(&buf[frame_end..]);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_handshake(host: &str) -> Vec<u8> {
        let mut inner = Vec::new();
        push_varint(&mut inner, 0);
        push_varint(&mut inner, 766);
        push_varint(&mut inner, host.len() as u32);
        inner.extend_from_slice(host.as_bytes());
        inner.extend_from_slice(&25565u16.to_be_bytes());
        push_varint(&mut inner, 2);

        let mut pkt = Vec::new();
        push_varint(&mut pkt, inner.len() as u32);
        pkt.extend_from_slice(&inner);
        pkt
    }

    #[test]
    fn rewrites_localhost_handshake_with_zircon_slug() {
        let raw = make_handshake("127.0.0.1\0FML2\0");
        let rewritten = rewrite_handshake_with_slug(&raw, "mc.example.com", "survival")
            .expect("valid handshake");
        let text = String::from_utf8_lossy(&rewritten);
        assert!(text.contains("mc.example.com\0ZIRCON:survival\0FML2\0"));
    }

    #[tokio::test]
    async fn relay_forwards_tagged_handshake_over_localhost() {
        let upstream = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let upstream_port = upstream.local_addr().unwrap().port();
        let upstream_task = tokio::spawn(async move {
            let (mut sock, _) = upstream.accept().await.unwrap();
            let mut buf = [0u8; 512];
            let n = sock.read(&mut buf).await.unwrap();
            sock.write_all(b"RELAY_OK").await.unwrap();
            let _ = sock.shutdown().await;
            buf[..n].to_vec()
        });

        let (relay_port, relay_handle) = start_handshake_tagging_relay(
            "127.0.0.1".to_string(),
            upstream_port,
            "survival".to_string(),
        )
        .await
        .unwrap();

        let mut client = TcpStream::connect(("127.0.0.1", relay_port)).await.unwrap();
        client.write_all(&make_handshake("127.0.0.1")).await.unwrap();
        let mut resp = Vec::new();
        client.read_to_end(&mut resp).await.unwrap();
        assert_eq!(resp, b"RELAY_OK");

        let received = upstream_task.await.unwrap();
        assert!(String::from_utf8_lossy(&received).contains("127.0.0.1\0ZIRCON:survival"));
        relay_handle.abort();
    }
}
