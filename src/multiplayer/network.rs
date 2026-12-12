use super::protocol::{decode, encode, Msg};
use std::net::{SocketAddr, UdpSocket};

pub struct Net {
    sock: UdpSocket,
    buf: Vec<u8>,
}

impl Net {
    pub fn bind(port: u16) -> Result<Net, String> {
        let s = UdpSocket::bind(("0.0.0.0", port)).map_err(|e| format!("Gagal membuka port {}: {}", port, e))?;
        s.set_nonblocking(true).map_err(|e| e.to_string())?;
        let _ = s.set_broadcast(true);
        Ok(Net { sock: s, buf: vec![0u8; 65535] })
    }

    pub fn send(&self, to: SocketAddr, msg: &Msg) {
        let b = encode(msg);
        let _ = self.sock.send_to(&b, to);
    }

    pub fn broadcast(&self, port: u16, msg: &Msg) {
        self.send(SocketAddr::from(([255, 255, 255, 255], port)), msg);
    }

    /// Ambil semua paket yang menunggu (non-blocking).
    pub fn recv(&mut self) -> Vec<(SocketAddr, Msg)> {
        let mut out = Vec::new();
        for _ in 0..256 {
            match self.sock.recv_from(&mut self.buf) {
                Ok((n, from)) => {
                    if let Some(m) = decode(&self.buf[..n]) {
                        out.push((from, m));
                    }
                }
                Err(_) => break,
            }
        }
        out
    }
}

/// Alamat IP lokal (untuk ditampilkan ke pemain lain). Memprioritaskan jaringan privat/hotspot.
pub fn local_ip() -> String {
    for target in ["192.168.43.1:80", "192.168.1.1:80", "192.168.0.1:80", "10.0.0.1:80", "172.16.0.1:80", "8.8.8.8:80"] {
        if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
            if s.connect(target).is_ok() {
                if let Ok(a) = s.local_addr() {
                    let ip = a.ip();
                    if !ip.is_unspecified() && !ip.is_loopback() {
                        return ip.to_string();
                    }
                }
            }
        }
    }
    "127.0.0.1".to_string()
}
