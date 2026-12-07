// SPDX-License-Identifier: AGPL-3.0-only
//! Rust ProudNet + RSA/AES headless client for end-to-end tests and automation.

use std::net::SocketAddr;
use std::time::Duration;

use darkblood_crypto::rsa::oaep_encrypt_der;
use darkblood_crypto::{Aes, envelope_encrypt};
use darkblood_protocol::jser::{ParsedEvent, event, parse_event};
use darkblood_protocol::proudnet::{blob, frame, pop_frame, read_scalar};
use rand::RngCore;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

/// Headless Dark Blood client performing the real ProudNet RSA/AES handshake.
pub struct HeadlessClient {
    stream: TcpStream,
    aes: Aes,
    enc_counter: u16,
    pub host_id: u32,
    read_buf: Vec<u8>,
}

impl HeadlessClient {
    /// Connect to a game or relay listener and complete the ProudNet handshake.
    pub async fn connect(addr: SocketAddr) -> Result<Self, String> {
        let mut stream = TcpStream::connect(addr)
            .await
            .map_err(|e| format!("connect {addr}: {e}"))?;
        let _ = stream.set_nodelay(true);
        let mut read_buf = Vec::new();

        // 1. C->S 0x30 transport report
        let report = [0x30, 0x0f, 0x00, 0x00, 0x40];
        stream
            .write_all(&frame(&report).map_err(|e| e.to_string())?)
            .await
            .map_err(|e| e.to_string())?;

        // 2. S->C 0x05 settings + RSA public DER
        let hint = recv_payload_raw(&mut stream, &mut read_buf).await?;
        if hint.first() != Some(&0x05) {
            return Err(format!("expected 0x05 hint, got {:?}", hint.first()));
        }
        // 0x05, 0x00, 40-byte settings, scalar len + pub_der
        let settings_end = 2 + crate::transport::server_settings().len();
        let (key_len, key_start) = read_scalar(&hint, settings_end)
            .map_err(|e| e.to_string())?
            .ok_or("truncated RSA key length")?;
        let pub_der = &hint[key_start..key_start + key_len as usize];

        // 3. C->S 0x06 RSA-OAEP encrypted AES key + AES-enveloped fast key
        let mut session_key = [0u8; 16];
        let mut fast_key = [0u8; 64];
        rand::thread_rng().fill_bytes(&mut session_key);
        rand::thread_rng().fill_bytes(&mut fast_key);
        let aes = Aes::new(&session_key).map_err(|e| e.to_string())?;
        let enc_session = oaep_encrypt_der(pub_der, &session_key, "").map_err(|e| e.to_string())?;
        let enc_fast = envelope_encrypt(&aes, &fast_key);

        let mut keys_msg = Vec::with_capacity(1 + enc_session.len() + enc_fast.len() + 10);
        keys_msg.push(0x06);
        keys_msg.extend_from_slice(&blob(&enc_session));
        keys_msg.extend_from_slice(&blob(&enc_fast));
        stream
            .write_all(&frame(&keys_msg).map_err(|e| e.to_string())?)
            .await
            .map_err(|e| e.to_string())?;

        // 4. S->C 0x07 accepted
        let ack7 = recv_payload_raw(&mut stream, &mut read_buf).await?;
        if ack7 != [0x07] {
            return Err(format!("expected 0x07, got {ack7:02x?}"));
        }

        // 5. C->S 0x08 connection request
        stream
            .write_all(&frame(&[0x08]).map_err(|e| e.to_string())?)
            .await
            .map_err(|e| e.to_string())?;

        // 6. S->C 0x0B connection success
        let ok = recv_payload_raw(&mut stream, &mut read_buf).await?;
        if ok.first() != Some(&0x0b) || ok.len() < 5 {
            return Err(format!("expected 0x0b, got {ok:02x?}"));
        }
        let host_id = u32::from_le_bytes(ok[1..5].try_into().expect("4"));

        Ok(Self {
            stream,
            aes,
            enc_counter: 0,
            host_id,
            read_buf,
        })
    }

    /// Send an AES-encrypted `JEvent` (ProudNet type `0x26` wrapping type `0x02`).
    pub async fn send_event(
        &mut self,
        opcode: u32,
        body: &[u8],
        correlation: u64,
    ) -> Result<(), String> {
        let ev = event(opcode, body, correlation, false);
        let mut inner = Vec::with_capacity(3 + ev.len());
        inner.extend_from_slice(&self.enc_counter.to_le_bytes());
        self.enc_counter = self.enc_counter.wrapping_add(1);
        inner.push(0x02);
        inner.extend_from_slice(&ev);
        let enc = envelope_encrypt(&self.aes, &inner);
        let mut payload = Vec::with_capacity(2 + 5 + enc.len());
        payload.push(0x26);
        payload.push(1); // encryption mode: AES reliable
        payload.extend_from_slice(&blob(&enc));
        self.send_raw_payload(&payload).await
    }

    /// Send a raw ProudNet payload (framed automatically).
    pub async fn send_raw_payload(&mut self, payload: &[u8]) -> Result<(), String> {
        let wire = frame(payload).map_err(|e| e.to_string())?;
        self.stream
            .write_all(&wire)
            .await
            .map_err(|e| e.to_string())
    }

    /// Receive the next raw ProudNet payload with a 3-second timeout.
    pub async fn recv_payload(&mut self) -> Result<Vec<u8>, String> {
        recv_payload_raw(&mut self.stream, &mut self.read_buf).await
    }

    /// Receive the next `JEvent` (type `0x02`), skipping non-event control frames.
    pub async fn recv_event(&mut self) -> Result<ParsedEvent, String> {
        loop {
            let p = self.recv_payload().await?;
            if p.first() == Some(&0x02) {
                return parse_event(&p[1..], true).map_err(|e| e.to_string());
            }
        }
    }

    /// Wait for a specific `JEvent` opcode, discarding earlier notices.
    pub async fn recv_opcode(&mut self, expected: u32) -> Result<ParsedEvent, String> {
        for _ in 0..128 {
            let ev = self.recv_event().await?;
            if ev.opcode == expected {
                return Ok(ev);
            }
        }
        Err(format!("timed out waiting for opcode {expected}"))
    }
}

async fn recv_payload_raw(
    stream: &mut TcpStream,
    read_buf: &mut Vec<u8>,
) -> Result<Vec<u8>, String> {
    let mut tmp = [0u8; 8192];
    loop {
        if let Some(p) = pop_frame(read_buf).map_err(|e| e.to_string())? {
            return Ok(p);
        }
        let n = timeout(Duration::from_secs(3), stream.read(&mut tmp))
            .await
            .map_err(|_| "read timeout".to_owned())?
            .map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("connection closed".to_owned());
        }
        read_buf.extend_from_slice(&tmp[..n]);
    }
}
