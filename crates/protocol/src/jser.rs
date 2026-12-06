// SPDX-License-Identifier: AGPL-3.0-only
//! `JSerBuffer` and `JEvent` binary serialization primitives.
//!
//! `JSerBuffer` varuints use 7-bit groups terminated by a byte with bit 7 **set**
//! (the inverse of standard LEB128).

use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};
use std::net::Ipv4Addr;

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

/// Header word at the start of client request bodies (`0x7FFFFFFF`, `ff ff ff 7f`).
pub const REQUEST_HEADER: u32 = 0x7fff_ffff;
pub const REQUEST_HEADER_BYTES: [u8; 4] = [0xff, 0xff, 0xff, 0x7f];

/// Container tags used by `JSerBuffer`.
pub const TAG_PAIR: u8 = 0x0f;
pub const TAG_VECTOR: u8 = 0x10;
pub const TAG_SET: u8 = 0x13;
pub const TAG_MAP: u8 = 0x17;

/// Errors raised during `JSerBuffer` / `JEvent` decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    Truncated {
        needed: usize,
        remaining: usize,
    },
    TruncatedVaruint,
    VaruintTooLong,
    TruncatedEventHeader,
    TruncatedEventBody,
    OddWideStringLength(usize),
    UnexpectedTag {
        expected: u8,
        actual: u8,
        offset: usize,
    },
    UnexpectedBytes {
        offset: usize,
    },
    NonEmptyUnknownContainer {
        tag: Option<u8>,
        count: u32,
    },
    TrailingBytes(usize),
    InvalidHeader(u32),
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated { needed, remaining } => {
                write!(f, "truncated read: needed {needed} bytes, have {remaining}")
            }
            Self::TruncatedVaruint => write!(f, "truncated J-varuint"),
            Self::VaruintTooLong => write!(f, "J-varuint too long"),
            Self::TruncatedEventHeader => write!(f, "truncated JEvent header"),
            Self::TruncatedEventBody => write!(f, "truncated JEvent body"),
            Self::OddWideStringLength(len) => write!(f, "odd J-wstring byte length {len}"),
            Self::UnexpectedTag {
                expected,
                actual,
                offset,
            } => write!(
                f,
                "expected tag 0x{expected:02x}, got 0x{actual:02x} at offset {offset}"
            ),
            Self::UnexpectedBytes { offset } => write!(f, "unexpected literal bytes at {offset}"),
            Self::NonEmptyUnknownContainer { tag, count } => {
                write!(
                    f,
                    "container {tag:?} with {count} elements of unknown layout"
                )
            }
            Self::TrailingBytes(n) => write!(f, "{n} unexpected trailing bytes"),
            Self::InvalidHeader(h) => {
                write!(f, "expected request header 0x7fffffff, got 0x{h:08x}")
            }
        }
    }
}

impl std::error::Error for WireError {}

/// Encode a `u32` as a `JSerBuffer` varuint (bit 7 set on the final byte).
pub fn varuint(mut value: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(5);
    while value >= 128 {
        out.push((value & 0x7f) as u8);
        value >>= 7;
    }
    out.push((value as u8) | 0x80);
    out
}

/// Decode a `JSerBuffer` varuint starting at `offset`, returning `(value, next_offset)`.
pub fn read_varuint(data: &[u8], mut offset: usize) -> Result<(u32, usize), WireError> {
    let mut value: u64 = 0;
    let mut shift: u32 = 0;
    loop {
        if offset >= data.len() {
            return Err(WireError::TruncatedVaruint);
        }
        let byte = data[offset];
        offset += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 != 0 {
            if value > u64::from(u32::MAX) {
                return Err(WireError::VaruintTooLong);
            }
            return Ok((value as u32, offset));
        }
        shift += 7;
        if shift > 35 {
            return Err(WireError::VaruintTooLong);
        }
    }
}

/// Decoded `JEvent` envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedEvent {
    pub opcode: u32,
    pub correlation: u64,
    pub compressed: bool,
    pub body: Vec<u8>,
}

/// Encode a `JEvent` envelope (`opcode`, `correlation`, `body`, optional zlib compression).
pub fn event(opcode: u32, body: &[u8], correlation: u64, compress: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + body.len());
    out.extend_from_slice(&opcode.to_le_bytes());
    out.extend_from_slice(&correlation.to_le_bytes());
    if body.is_empty() {
        out.extend_from_slice(&varuint(0));
        return out;
    }
    if compress {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(body).expect("zlib write to Vec");
        let zlib_bytes = enc.finish().expect("zlib finish");
        let mut compressed_body = Vec::with_capacity(4 + zlib_bytes.len());
        compressed_body.extend_from_slice(&(body.len() as u32).to_le_bytes());
        compressed_body.extend_from_slice(&zlib_bytes);
        out.extend_from_slice(&varuint(compressed_body.len() as u32));
        out.push(1);
        out.extend_from_slice(&compressed_body);
    } else {
        out.extend_from_slice(&varuint(body.len() as u32));
        out.push(0);
        out.extend_from_slice(body);
    }
    out
}

/// Parse a `JEvent` envelope, optionally inflating zlib-compressed bodies.
pub fn parse_event(data: &[u8], decompress: bool) -> Result<ParsedEvent, WireError> {
    if data.len() < 13 {
        return Err(WireError::TruncatedEventHeader);
    }
    let opcode = u32::from_le_bytes(data[0..4].try_into().expect("4 bytes"));
    let correlation = u64::from_le_bytes(data[4..12].try_into().expect("8 bytes"));
    let (size_u32, offset) = read_varuint(data, 12)?;
    let size = size_u32 as usize;
    if size == 0 {
        return Ok(ParsedEvent {
            opcode,
            correlation,
            compressed: false,
            body: Vec::new(),
        });
    }
    if offset + 1 + size > data.len() {
        return Err(WireError::TruncatedEventBody);
    }
    let compressed = data[offset] != 0;
    let raw = &data[offset + 1..offset + 1 + size];
    let body = if compressed && decompress {
        inflate_event_body(raw)
    } else {
        raw.to_vec()
    };
    Ok(ParsedEvent {
        opcode,
        correlation,
        compressed,
        body,
    })
}

fn inflate_event_body(raw: &[u8]) -> Vec<u8> {
    // Client form: 4-byte uncompressed length + zlib stream (0x78 ...).
    // Some client events (e.g. 2203) set compressed=true with raw uninflated bodies.
    if raw.len() > 6 && raw[4] == 0x78 {
        let expected_len = u32::from_le_bytes(raw[0..4].try_into().expect("4 bytes")) as usize;
        let mut decoder = ZlibDecoder::new(&raw[4..]);
        let mut inflated = Vec::new();
        if decoder.read_to_end(&mut inflated).is_ok() && inflated.len() == expected_len {
            return inflated;
        }
    } else {
        let mut decoder = ZlibDecoder::new(raw);
        let mut inflated = Vec::new();
        if decoder.read_to_end(&mut inflated).is_ok() {
            return inflated;
        }
    }
    raw.to_vec()
}

/// Bounds-checked reader for `JSerBuffer` binary streams.
#[derive(Debug, Clone)]
pub struct JSerReader<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> JSerReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.offset)
    }

    pub fn has_remaining(&self) -> bool {
        self.offset < self.data.len()
    }

    pub fn peek(&self, count: usize) -> &'a [u8] {
        let end = (self.offset + count).min(self.data.len());
        &self.data[self.offset..end]
    }

    pub fn read_bytes(&mut self, count: usize) -> Result<&'a [u8], WireError> {
        if count > self.remaining() {
            return Err(WireError::Truncated {
                needed: count,
                remaining: self.remaining(),
            });
        }
        let slice = &self.data[self.offset..self.offset + count];
        self.offset += count;
        Ok(slice)
    }

    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], WireError> {
        let slice = self.read_bytes(N)?;
        Ok(slice.try_into().expect("exact length"))
    }

    pub fn read_varuint(&mut self) -> Result<u32, WireError> {
        let (val, next) = read_varuint(self.data, self.offset)?;
        self.offset = next;
        Ok(val)
    }

    pub fn read_bool(&mut self) -> Result<bool, WireError> {
        Ok(self.read_u8()? != 0)
    }

    pub fn read_i8(&mut self) -> Result<i8, WireError> {
        Ok(self.read_array::<1>()?[0] as i8)
    }

    pub fn read_u8(&mut self) -> Result<u8, WireError> {
        Ok(self.read_array::<1>()?[0])
    }

    pub fn read_i16(&mut self) -> Result<i16, WireError> {
        Ok(i16::from_le_bytes(self.read_array::<2>()?))
    }

    pub fn read_u16(&mut self) -> Result<u16, WireError> {
        Ok(u16::from_le_bytes(self.read_array::<2>()?))
    }

    pub fn read_i32(&mut self) -> Result<i32, WireError> {
        Ok(i32::from_le_bytes(self.read_array::<4>()?))
    }

    pub fn read_u32(&mut self) -> Result<u32, WireError> {
        Ok(u32::from_le_bytes(self.read_array::<4>()?))
    }

    pub fn read_i64(&mut self) -> Result<i64, WireError> {
        Ok(i64::from_le_bytes(self.read_array::<8>()?))
    }

    pub fn read_u64(&mut self) -> Result<u64, WireError> {
        Ok(u64::from_le_bytes(self.read_array::<8>()?))
    }

    pub fn read_f32(&mut self) -> Result<f32, WireError> {
        Ok(f32::from_le_bytes(self.read_array::<4>()?))
    }

    pub fn read_f64(&mut self) -> Result<f64, WireError> {
        Ok(f64::from_le_bytes(self.read_array::<8>()?))
    }

    pub fn read_ipv4(&mut self) -> Result<Ipv4Addr, WireError> {
        let [a, b, c, d] = self.read_array::<4>()?;
        Ok(Ipv4Addr::new(a, b, c, d))
    }

    pub fn read_wstring(&mut self) -> Result<String, WireError> {
        let byte_len = self.read_varuint()? as usize;
        if !byte_len.is_multiple_of(2) {
            return Err(WireError::OddWideStringLength(byte_len));
        }
        let raw = self.read_bytes(byte_len)?;
        Ok(decode_utf16le_trim_nul(raw))
    }

    pub fn read_wstring_z(&mut self) -> Result<String, WireError> {
        let start = self.offset;
        loop {
            let unit = self.read_array::<2>()?;
            if unit == [0, 0] {
                let raw = &self.data[start..self.offset - 2];
                return Ok(decode_utf16le(raw));
            }
        }
    }

    pub fn read_astring(&mut self) -> Result<String, WireError> {
        let byte_len = self.read_varuint()? as usize;
        let raw = self.read_bytes(byte_len)?;
        Ok(String::from_utf8_lossy(raw)
            .trim_end_matches('\0')
            .to_owned())
    }

    pub fn read_wrest(&mut self) -> Result<String, WireError> {
        let raw = self.read_rest();
        if !raw.len().is_multiple_of(2) {
            return Err(WireError::OddWideStringLength(raw.len()));
        }
        Ok(decode_utf16le_trim_nul(raw))
    }

    pub fn read_rest(&mut self) -> &'a [u8] {
        let slice = &self.data[self.offset..];
        self.offset = self.data.len();
        slice
    }

    pub fn expect_tag(&mut self, expected: u8) -> Result<(), WireError> {
        let offset = self.offset;
        let actual = self.read_u8()?;
        if actual != expected {
            return Err(WireError::UnexpectedTag {
                expected,
                actual,
                offset,
            });
        }
        Ok(())
    }

    pub fn expect_bytes(&mut self, expected: &[u8]) -> Result<(), WireError> {
        let offset = self.offset;
        let actual = self.read_bytes(expected.len())?;
        if actual != expected {
            return Err(WireError::UnexpectedBytes { offset });
        }
        Ok(())
    }

    pub fn read_vector<T, F>(&mut self, mut item: F) -> Result<Vec<T>, WireError>
    where
        F: FnMut(&mut Self) -> Result<T, WireError>,
    {
        let count = self.read_varuint()? as usize;
        let mut out = Vec::with_capacity(count.min(4096));
        for _ in 0..count {
            out.push(item(self)?);
        }
        Ok(out)
    }

    pub fn read_tagged_vector<T, F>(&mut self, item: F) -> Result<Vec<T>, WireError>
    where
        F: FnMut(&mut Self) -> Result<T, WireError>,
    {
        self.expect_tag(TAG_VECTOR)?;
        self.read_vector(item)
    }

    pub fn read_tagged_set<T, F>(&mut self, item: F) -> Result<Vec<T>, WireError>
    where
        F: FnMut(&mut Self) -> Result<T, WireError>,
    {
        self.expect_tag(TAG_SET)?;
        self.read_vector(item)
    }

    pub fn read_tagged_map<K, V, FK, FV>(
        &mut self,
        mut key: FK,
        mut val: FV,
    ) -> Result<BTreeMap<K, V>, WireError>
    where
        K: Ord,
        FK: FnMut(&mut Self) -> Result<K, WireError>,
        FV: FnMut(&mut Self) -> Result<V, WireError>,
    {
        self.expect_tag(TAG_MAP)?;
        let count = self.read_varuint()? as usize;
        let mut map = BTreeMap::new();
        for _ in 0..count {
            self.expect_tag(TAG_PAIR)?;
            let k = key(self)?;
            let v = val(self)?;
            map.insert(k, v);
        }
        Ok(map)
    }

    pub fn read_empty_container(&mut self, tag: Option<u8>) -> Result<(), WireError> {
        if let Some(t) = tag {
            self.expect_tag(t)?;
        }
        let count = self.read_varuint()?;
        if count != 0 {
            return Err(WireError::NonEmptyUnknownContainer { tag, count });
        }
        Ok(())
    }
}

/// Symmetric writer for `JSerBuffer` payloads.
#[derive(Debug, Default, Clone)]
pub struct JSerWriter {
    buf: Vec<u8>,
}

impl JSerWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn write_bytes(&mut self, data: &[u8]) {
        self.buf.extend_from_slice(data);
    }

    pub fn write_varuint(&mut self, value: u32) {
        self.buf.extend_from_slice(&varuint(value));
    }

    pub fn write_bool(&mut self, value: bool) {
        self.buf.push(u8::from(value));
    }

    pub fn write_i8(&mut self, value: i8) {
        self.buf.push(value as u8);
    }

    pub fn write_u8(&mut self, value: u8) {
        self.buf.push(value);
    }

    pub fn write_i16(&mut self, value: i16) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_u16(&mut self, value: u16) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_i32(&mut self, value: i32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_u32(&mut self, value: u32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_i64(&mut self, value: i64) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_u64(&mut self, value: u64) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_f32(&mut self, value: f32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_f64(&mut self, value: f64) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_ipv4(&mut self, addr: Ipv4Addr) {
        self.buf.extend_from_slice(&addr.octets());
    }

    pub fn write_wstring(&mut self, text: &str) {
        let units: Vec<u16> = text.encode_utf16().collect();
        self.write_varuint((units.len() * 2) as u32);
        for u in units {
            self.buf.extend_from_slice(&u.to_le_bytes());
        }
    }

    pub fn write_wstring_z(&mut self, text: &str) {
        for u in text.encode_utf16() {
            self.buf.extend_from_slice(&u.to_le_bytes());
        }
        self.buf.extend_from_slice(&[0, 0]);
    }

    pub fn write_astring(&mut self, text: &str) {
        let bytes = text.as_bytes();
        self.write_varuint(bytes.len() as u32);
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_wrest(&mut self, text: &str) {
        for u in text.encode_utf16() {
            self.buf.extend_from_slice(&u.to_le_bytes());
        }
    }

    pub fn write_raw(&mut self, data: &[u8], size: usize) {
        let copy_len = data.len().min(size);
        self.buf.extend_from_slice(&data[..copy_len]);
        if copy_len < size {
            self.buf.resize(self.buf.len() + (size - copy_len), 0);
        }
    }

    pub fn write_empty_container(&mut self, tag: Option<u8>) {
        if let Some(t) = tag {
            self.buf.push(t);
        }
        self.buf.push(0x80);
    }

    pub fn write_tagged_vector<T, F>(&mut self, items: &[T], mut write_item: F)
    where
        F: FnMut(&mut Self, &T),
    {
        self.write_u8(TAG_VECTOR);
        self.write_varuint(items.len() as u32);
        for item in items {
            write_item(self, item);
        }
    }

    pub fn write_tagged_set<T, F>(&mut self, items: &[T], mut write_item: F)
    where
        F: FnMut(&mut Self, &T),
    {
        self.write_u8(TAG_SET);
        self.write_varuint(items.len() as u32);
        for item in items {
            write_item(self, item);
        }
    }

    pub fn write_tagged_map<K, V, FK, FV>(
        &mut self,
        map: &BTreeMap<K, V>,
        mut write_key: FK,
        mut write_val: FV,
    ) where
        FK: FnMut(&mut Self, &K),
        FV: FnMut(&mut Self, &V),
    {
        self.write_u8(TAG_MAP);
        self.write_varuint(map.len() as u32);
        for (k, v) in map {
            self.write_u8(TAG_PAIR);
            write_key(self, k);
            write_val(self, v);
        }
    }
}

fn decode_utf16le(raw: &[u8]) -> String {
    let units: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_le_bytes(c))
        .collect();
    String::from_utf16_lossy(&units)
}

fn decode_utf16le_trim_nul(raw: &[u8]) -> String {
    decode_utf16le(raw).trim_end_matches('\0').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varuint_inverted_terminal_bit() {
        assert_eq!(varuint(0), [0x80]);
        assert_eq!(varuint(1), [0x81]);
        assert_eq!(varuint(127), [0xff]);
        assert_eq!(varuint(128), [0x00, 0x81]);
        assert_eq!(varuint(255), [0x7f, 0x81]);
        assert_eq!(varuint(16383), [0x7f, 0xff]);
        assert_eq!(varuint(16384), [0x00, 0x00, 0x81]);

        for v in [0u32, 1, 127, 128, 255, 16383, 16384, 0x00ff_ffff, u32::MAX] {
            let enc = varuint(v);
            assert_eq!(read_varuint(&enc, 0).unwrap(), (v, enc.len()));
        }
    }

    #[test]
    fn jevent_roundtrip_uncompressed_and_compressed() {
        let empty = event(2001, &[], 0, false);
        let parsed = parse_event(&empty, true).unwrap();
        assert_eq!(parsed.opcode, 2001);
        assert_eq!(parsed.correlation, 0);
        assert!(!parsed.compressed);
        assert!(parsed.body.is_empty());

        let payload = b"DarkBlood event payload repeated repeated repeated!";
        let raw_ev = event(2007, payload, 42, false);
        let p_raw = parse_event(&raw_ev, true).unwrap();
        assert_eq!(p_raw.opcode, 2007);
        assert_eq!(p_raw.correlation, 42);
        assert!(!p_raw.compressed);
        assert_eq!(p_raw.body, payload);

        let cmp_ev = event(2007, payload, 99, true);
        let p_cmp = parse_event(&cmp_ev, true).unwrap();
        assert_eq!(p_cmp.opcode, 2007);
        assert_eq!(p_cmp.correlation, 99);
        assert!(p_cmp.compressed);
        assert_eq!(p_cmp.body, payload);
    }

    #[test]
    fn reader_writer_roundtrip() {
        let mut w = JSerWriter::new();
        w.write_u32(REQUEST_HEADER);
        w.write_i16(-1234);
        w.write_wstring("Elwood");
        w.write_wstring_z("Act1");
        w.write_astring("narrow");
        w.write_ipv4(Ipv4Addr::new(127, 0, 0, 1));
        w.write_tagged_vector(&[10u32, 20, 30], |w, &v| w.write_u32(v));
        let mut map = BTreeMap::new();
        map.insert(1i32, "one".to_owned());
        map.insert(2i32, "two".to_owned());
        w.write_tagged_map(&map, |w, &k| w.write_i32(k), |w, v| w.write_wstring(v));

        let bytes = w.into_bytes();
        let mut r = JSerReader::new(&bytes);
        assert_eq!(r.read_u32().unwrap(), REQUEST_HEADER);
        assert_eq!(r.read_i16().unwrap(), -1234);
        assert_eq!(r.read_wstring().unwrap(), "Elwood");
        assert_eq!(r.read_wstring_z().unwrap(), "Act1");
        assert_eq!(r.read_astring().unwrap(), "narrow");
        assert_eq!(r.read_ipv4().unwrap(), Ipv4Addr::new(127, 0, 0, 1));
        assert_eq!(
            r.read_tagged_vector(JSerReader::read_u32).unwrap(),
            vec![10, 20, 30]
        );
        assert_eq!(
            r.read_tagged_map(JSerReader::read_i32, JSerReader::read_wstring)
                .unwrap(),
            map
        );
        assert!(!r.has_remaining());
    }
}
