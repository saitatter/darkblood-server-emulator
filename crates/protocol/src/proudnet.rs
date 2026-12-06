// SPDX-License-Identifier: AGPL-3.0-only
//! Dark Blood's observed ProudNet framing (x86 client 1.6.5#0).
//!
//! ProudNet scalars are width-prefixed signed little-endian integers (`1`, `2`, `4`, or `8` bytes),
//! distinct from `JSerBuffer` varuints in [`crate::jser`].

use std::fmt;

pub const MAGIC: [u8; 2] = [0x13, 0x57];
pub const MAX_FRAME: usize = 1024 * 1024;

/// The client's Fast cipher dispatch accepts 512, 1024 or 2048 bits.
pub const FAST_KEY_BITS: u32 = 512;

/// Default local relay port.
pub const RELAY_PORT: u16 = 9401;

/// Square UIDs carry the server-list key in bits 54-58.
pub const SQUARE_UID_KEY_BITS: u64 = 0x1f << 54;
pub const SQUARE_UID_MASK: u64 = (1u64 << 54) - 1;
pub const PEER_SERVER_BITS: u64 = SQUARE_UID_KEY_BITS;

/// Errors raised while parsing or building ProudNet frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    InvalidScalarWidth(u8),
    InvalidMagic([u8; 2]),
    InvalidFrameLength(i64),
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScalarWidth(w) => write!(f, "invalid ProudNet scalar width: {w}"),
            Self::InvalidMagic([a, b]) => {
                write!(f, "invalid ProudNet frame magic: 0x{a:02x}{b:02x}")
            }
            Self::InvalidFrameLength(len) => write!(f, "invalid ProudNet frame length: {len}"),
        }
    }
}

impl std::error::Error for ProtocolError {}

/// Encode a signed 64-bit integer as a width-prefixed ProudNet scalar.
pub fn scalar(value: i64) -> Vec<u8> {
    if let Ok(v) = i8::try_from(value) {
        vec![1, v as u8]
    } else if let Ok(v) = i16::try_from(value) {
        let mut out = Vec::with_capacity(3);
        out.push(2);
        out.extend_from_slice(&v.to_le_bytes());
        out
    } else if let Ok(v) = i32::try_from(value) {
        let mut out = Vec::with_capacity(5);
        out.push(4);
        out.extend_from_slice(&v.to_le_bytes());
        out
    } else {
        let mut out = Vec::with_capacity(9);
        out.push(8);
        out.extend_from_slice(&value.to_le_bytes());
        out
    }
}

/// Read a ProudNet scalar starting at `offset`.
///
/// Returns `Ok(None)` when `data` is truncated, `Ok(Some((value, next_offset)))` on success,
/// or `Err(ProtocolError::InvalidScalarWidth)` if the width prefix is not `1`, `2`, `4`, or `8`.
pub fn read_scalar(data: &[u8], offset: usize) -> Result<Option<(i64, usize)>, ProtocolError> {
    if offset >= data.len() {
        return Ok(None);
    }
    let width = data[offset];
    let byte_len = match width {
        1 | 2 | 4 | 8 => width as usize,
        other => return Err(ProtocolError::InvalidScalarWidth(other)),
    };
    let end = offset + 1 + byte_len;
    if end > data.len() {
        return Ok(None);
    }
    let slice = &data[offset + 1..end];
    let value = match width {
        1 => i64::from(slice[0] as i8),
        2 => i64::from(i16::from_le_bytes([slice[0], slice[1]])),
        4 => i64::from(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])),
        8 => i64::from_le_bytes(slice.try_into().expect("8 bytes")),
        _ => unreachable!(),
    };
    Ok(Some((value, end)))
}

/// Wrap `payload` in a ProudNet TCP frame (`0x13 0x57` + scalar length + payload).
pub fn frame(payload: &[u8]) -> Result<Vec<u8>, ProtocolError> {
    if payload.is_empty() || payload.len() > MAX_FRAME {
        return Err(ProtocolError::InvalidFrameLength(payload.len() as i64));
    }
    let len_scalar = scalar(payload.len() as i64);
    let mut out = Vec::with_capacity(2 + len_scalar.len() + payload.len());
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&len_scalar);
    out.extend_from_slice(payload);
    Ok(out)
}

/// Pop one complete ProudNet frame payload from `buffer`, or return `Ok(None)` if incomplete.
pub fn pop_frame(buffer: &mut Vec<u8>) -> Result<Option<Vec<u8>>, ProtocolError> {
    if buffer.len() < 2 {
        return Ok(None);
    }
    if buffer[..2] != MAGIC {
        return Err(ProtocolError::InvalidMagic([buffer[0], buffer[1]]));
    }
    let Some((size_i64, start)) = read_scalar(buffer, 2)? else {
        return Ok(None);
    };
    if size_i64 <= 0 || size_i64 as usize > MAX_FRAME {
        return Err(ProtocolError::InvalidFrameLength(size_i64));
    }
    let size = size_i64 as usize;
    if buffer.len() < start + size {
        return Ok(None);
    }
    let payload = buffer[start..start + size].to_vec();
    buffer.drain(..start + size);
    Ok(Some(payload))
}

/// Prefix a byte slice with a ProudNet scalar length.
pub fn blob(data: &[u8]) -> Vec<u8> {
    let mut out = scalar(data.len() as i64);
    out.extend_from_slice(data);
    out
}

/// Encode a UTF-16LE string prefixed by its UTF-16 code-unit count as a ProudNet scalar.
pub fn wide_string(text: &str) -> Vec<u8> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out = scalar(units.len() as i64);
    out.reserve(units.len() * 2);
    for u in units {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

/// Build the ProudNet `0x0B` connection-success payload.
pub fn connection_success(
    host_id: u32,
    server_guid: &[u8; 16],
    peer_host: &str,
    peer_port: u16,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(1 + 4 + 16 + 2 + peer_host.len() * 2 + 4);
    out.push(0x0b);
    out.extend_from_slice(&host_id.to_le_bytes());
    out.extend_from_slice(server_guid);
    out.extend_from_slice(&blob(&[]));
    out.extend_from_slice(&wide_string(peer_host));
    out.extend_from_slice(&peer_port.to_le_bytes());
    out
}

/// 6-byte square relay endpoint (`127.0.0.1` + little-endian u16 port).
pub fn relay_address(port: u16) -> [u8; 6] {
    let [lo, hi] = port.to_le_bytes();
    [127, 0, 0, 1, lo, hi]
}

/// Wire square UID: server key 31 in bits 54-58 plus the local square id.
pub const fn square_uid(square_id: u64) -> u64 {
    SQUARE_UID_KEY_BITS | (square_id & SQUARE_UID_MASK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_scalar_boundaries() {
        assert_eq!(scalar(0), [0x01, 0x00]);
        assert_eq!(scalar(127), [0x01, 0x7f]);
        assert_eq!(scalar(-128), [0x01, 0x80]);

        assert_eq!(scalar(128), [0x02, 0x80, 0x00]);
        assert_eq!(scalar(32767), [0x02, 0xff, 0x7f]);
        assert_eq!(scalar(-129), [0x02, 0x7f, 0xff]);
        assert_eq!(scalar(-32768), [0x02, 0x00, 0x80]);

        assert_eq!(scalar(32768), [0x04, 0x00, 0x80, 0x00, 0x00]);
        assert_eq!(scalar(2_147_483_647), [0x04, 0xff, 0xff, 0xff, 0x7f]);
        assert_eq!(scalar(-2_147_483_648), [0x04, 0x00, 0x00, 0x00, 0x80]);

        assert_eq!(
            scalar(2_147_483_648),
            [0x08, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            scalar(-2_147_483_649),
            [0x08, 0xff, 0xff, 0xff, 0x7f, 0xff, 0xff, 0xff, 0xff]
        );
    }

    #[test]
    fn read_scalar_validation() {
        assert_eq!(read_scalar(&[0x01, 0x05], 0).unwrap(), Some((5, 2)));
        assert_eq!(read_scalar(&[0x02, 0x00, 0x01], 0).unwrap(), Some((256, 3)));
        assert_eq!(
            read_scalar(&[0x04, 0x00, 0x00, 0x01, 0x00], 0).unwrap(),
            Some((65536, 5))
        );

        assert_eq!(read_scalar(&[], 0).unwrap(), None);
        assert_eq!(read_scalar(&[0x02, 0x01], 0).unwrap(), None);
        assert_eq!(read_scalar(&[0x04, 0x01, 0x02, 0x03], 0).unwrap(), None);

        for invalid in [0u8, 3, 5, 6, 7, 9, 255] {
            assert_eq!(
                read_scalar(&[invalid, 0x01], 0),
                Err(ProtocolError::InvalidScalarWidth(invalid))
            );
        }
    }

    #[test]
    fn first_client_captured_frame_regression() {
        let mut fixture = vec![0x13, 0x57, 0x01, 0x05, 0x30, 0x0f, 0x00, 0x00, 0x40];
        let payload = pop_frame(&mut fixture).unwrap().unwrap();
        assert_eq!(payload, [0x30, 0x0f, 0x00, 0x00, 0x40]);
        assert!(fixture.is_empty());
    }

    #[test]
    fn fragmented_and_coalesced_frames() {
        let full = frame(b"DarkBlood_TCP_Test").unwrap();
        let mut buf = Vec::new();
        for &b in &full[..full.len() - 1] {
            buf.push(b);
            assert_eq!(pop_frame(&mut buf).unwrap(), None);
        }
        buf.push(*full.last().unwrap());
        assert_eq!(
            pop_frame(&mut buf).unwrap().as_deref(),
            Some(b"DarkBlood_TCP_Test".as_slice())
        );
        assert!(buf.is_empty());

        let mut coalesced = Vec::new();
        coalesced.extend_from_slice(&frame(b"Frame1").unwrap());
        coalesced.extend_from_slice(&frame(b"Frame2_Middle").unwrap());
        coalesced.extend_from_slice(&frame(b"Frame3_Last").unwrap());
        assert_eq!(
            pop_frame(&mut coalesced).unwrap().as_deref(),
            Some(b"Frame1".as_slice())
        );
        assert_eq!(
            pop_frame(&mut coalesced).unwrap().as_deref(),
            Some(b"Frame2_Middle".as_slice())
        );
        assert_eq!(
            pop_frame(&mut coalesced).unwrap().as_deref(),
            Some(b"Frame3_Last".as_slice())
        );
        assert_eq!(pop_frame(&mut coalesced).unwrap(), None);
    }

    #[test]
    fn invalid_magic_and_frame_lengths() {
        let mut bad = b"\x99\x99\x01\x05hello".to_vec();
        assert_eq!(
            pop_frame(&mut bad),
            Err(ProtocolError::InvalidMagic([0x99, 0x99]))
        );
        assert!(frame(&[]).is_err());
        assert!(frame(&vec![b'X'; MAX_FRAME + 1]).is_err());
    }
}
