//! The picture inside an OLE2FRAME (an object pasted into a drawing, such as a Paint picture).
//!
//! An OLE2FRAME's binary data (its 310 groups, DXF Reference: OLE2FRAME) starts with a short
//! header of AutoCAD's own (the frame's corners), followed by the embedded object as a compound
//! file (Microsoft's "Compound File Binary" format: sectors chained by an allocation table, with a
//! directory of named streams). The object's own data is the `\x01Ole10Native` stream (for a Paint
//! picture, a whole BMP file) and its last picture is the `\x02OlePres000` stream (often a device
//! independent bitmap). This module finds an image file among them: PNG, JPEG, BMP or TIFF bytes
//! for the image decoder. Pictures stored only as metafiles (most Word and Excel objects) are not
//! read. The data is hostile input: every offset and chain is checked and bounded.

use crate::{Handle, RawTag};

/// Most bytes of OLE data decoded from the hex groups.
pub const MAX_OLE_BYTES: usize = 256 << 20;
/// The compound file signature.
const SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
/// How far into the OLE data the compound file is looked for (AutoCAD's header is 128 bytes).
const MAX_HEADER: usize = 4096;
const END_OF_CHAIN: u32 = 0xFFFF_FFFE;
/// Sector numbers at or above this are markers, not sectors.
const MAX_SECTOR: u32 = 0xFFFF_FFFA;
/// Most directory entries read (hostile files).
const MAX_ENTRIES: usize = 4096;

/// The key under which an OLE2FRAME's decoded picture is kept in [`crate::Rasters`]: it can't
/// be an image file's path (`<` and `>` are not allowed in Windows file names).
pub fn ole_raster_key(handle: Handle) -> String {
    format!("<OLE2FRAME {:X}>", handle.0)
}

/// Why an OLE2FRAME's picture can't be shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OleError {
    /// The object holds no data, or its data is not a compound file.
    NoData,
    /// The object's picture is not a bitmap (a metafile, or a format not known).
    NotBitmap,
}

impl std::fmt::Display for OleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OleError::NoData => f.write_str("the object holds no readable data"),
            OleError::NotBitmap => f.write_str("its picture is not a bitmap (PNG, JPEG, BMP or TIFF), which can't be shown yet"),
        }
    }
}

/// The bytes of an image file (PNG, JPEG, BMP or TIFF) found in the OLE2FRAME whose groups are
/// `tags`.
pub fn ole_picture(tags: &[RawTag]) -> Result<Vec<u8>, OleError> {
    let data = ole_data(tags).ok_or(OleError::NoData)?;
    let start =
        data.get(..MAX_HEADER.min(data.len())).and_then(|h| h.windows(SIGNATURE.len()).position(|w| w == SIGNATURE)).ok_or(OleError::NoData)?;
    let cfb = Cfb::parse(data.get(start..).ok_or(OleError::NoData)?).ok_or(OleError::NoData)?;
    picture(&cfb).ok_or(OleError::NotBitmap)
}

/// The OLE data: the 310 groups outside application groups, hex decoded and joined, cut to the
/// length group 90 gives. `None` when a group is not hex or there is no data.
fn ole_data(tags: &[RawTag]) -> Option<Vec<u8>> {
    let mut in_app = false;
    let mut out = Vec::new();
    let mut length = None;
    for t in tags {
        match t.code {
            102 => in_app = t.value.starts_with('{'),
            90 if !in_app && length.is_none() => length = t.value.trim().parse::<usize>().ok(),
            310 if !in_app => {
                let s = t.value.trim().as_bytes();
                if s.len() % 2 != 0 || out.len().saturating_add(s.len() / 2) > MAX_OLE_BYTES {
                    return None;
                }
                for pair in s.chunks_exact(2) {
                    let (Some(h), Some(l)) = (pair.first().and_then(|&c| hex(c)), pair.get(1).and_then(|&c| hex(c))) else { return None };
                    out.push(h << 4 | l);
                }
            }
            _ => {}
        }
    }
    if let Some(n) = length.filter(|&n| n > 0 && n < out.len()) {
        out.truncate(n);
    }
    (!out.is_empty()).then_some(out)
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// A compound file read into its streams.
struct Cfb {
    /// Each stream's name and contents.
    streams: Vec<(String, Vec<u8>)>,
}

impl Cfb {
    fn parse(b: &[u8]) -> Option<Cfb> {
        if b.get(..8)? != SIGNATURE || u16_at(b, 0x1C)? != 0xFFFE {
            return None;
        }
        let shift = u16_at(b, 0x1E)?;
        let mini_shift = u16_at(b, 0x20)?;
        if !(7..=16).contains(&shift) || mini_shift >= shift {
            return None;
        }
        let size = 1usize << shift;
        let mini = 1usize << mini_shift;
        let sector = |n: u32| -> Option<&[u8]> {
            let at = usize::try_from(n).ok()?.checked_add(1)?.checked_mul(size)?;
            b.get(at..at.checked_add(size)?)
        };
        // The allocation table's sectors: 109 named in the header, then chained DIFAT sectors.
        let mut fat_sectors: Vec<u32> = (0..109).filter_map(|k| u32_at(b, 0x4C + 4 * k)).filter(|&s| s < MAX_SECTOR).collect();
        let mut difat = u32_at(b, 0x44)?;
        let most_sectors = b.len() / size;
        let mut hops = 0;
        while difat < MAX_SECTOR && hops < most_sectors {
            let s = sector(difat)?;
            let per = size / 4 - 1;
            fat_sectors.extend((0..per).filter_map(|k| u32_at(s, 4 * k)).filter(|&s| s < MAX_SECTOR));
            difat = u32_at(s, 4 * per)?;
            hops += 1;
        }
        let mut fat: Vec<u32> = Vec::new();
        for &n in fat_sectors.iter().take(most_sectors) {
            let s = sector(n)?;
            fat.extend((0..size / 4).filter_map(|k| u32_at(s, 4 * k)));
        }
        let chain = |start: u32| -> Vec<u32> {
            let mut out = Vec::new();
            let mut n = start;
            while n < MAX_SECTOR && out.len() < fat.len() {
                out.push(n);
                n = fat.get(usize::try_from(n).unwrap_or(usize::MAX)).copied().unwrap_or(END_OF_CHAIN);
            }
            out
        };
        let read = |start: u32, len: usize| -> Option<Vec<u8>> {
            let mut out = Vec::with_capacity(len.min(b.len()));
            for n in chain(start) {
                if out.len() >= len {
                    break;
                }
                out.extend_from_slice(sector(n)?);
            }
            (out.len() >= len).then(|| {
                out.truncate(len);
                out
            })
        };
        let dir_bytes: Vec<u8> = chain(u32_at(b, 0x30)?).iter().filter_map(|&n| sector(n)).flatten().copied().collect();
        let entries: Vec<&[u8]> = dir_bytes.chunks_exact(128).take(MAX_ENTRIES).collect();
        let cutoff = usize::try_from(u32_at(b, 0x38)?).ok()?;
        let major = u16_at(b, 0x1A)?;
        let entry_size = |e: &[u8]| -> Option<usize> {
            let low = u32_at(e, 120)?;
            let high = if major >= 4 { u32_at(e, 124)? } else { 0 };
            usize::try_from(u64::from(high) << 32 | u64::from(low)).ok().filter(|&n| n <= b.len())
        };
        // The mini stream (the root entry's data) and its allocation table hold the small streams.
        let root = entries.first().filter(|e| e.get(66) == Some(&5))?;
        let mini_stream = read(u32_at(root, 116)?, entry_size(root)?).unwrap_or_default();
        let mini_fat: Vec<u32> = {
            let count = usize::try_from(u32_at(b, 0x40)?).ok()?.min(most_sectors);
            read(u32_at(b, 0x3C)?, count.saturating_mul(size)).unwrap_or_default().chunks_exact(4).filter_map(|c| u32_at(c, 0)).collect()
        };
        let read_mini = |start: u32, len: usize| -> Option<Vec<u8>> {
            let mut out = Vec::with_capacity(len);
            let mut n = start;
            while out.len() < len && n < MAX_SECTOR {
                let at = usize::try_from(n).ok()?.checked_mul(mini)?;
                out.extend_from_slice(mini_stream.get(at..at.checked_add(mini)?)?);
                n = *mini_fat.get(usize::try_from(n).ok()?)?;
                if out.len() > mini_stream.len() {
                    return None;
                }
            }
            (out.len() >= len).then(|| {
                out.truncate(len);
                out
            })
        };
        let mut streams = Vec::new();
        for e in entries.iter().skip(1) {
            if e.get(66) != Some(&2) {
                continue;
            }
            let name_len = usize::from(u16_at(e, 64)?).min(64);
            let units: Vec<u16> = e.get(..name_len)?.chunks_exact(2).filter_map(|c| u16_at(c, 0)).take_while(|&u| u != 0).collect();
            let name = String::from_utf16_lossy(&units);
            let Some(len) = entry_size(e) else { continue };
            let start = u32_at(e, 116)?;
            let data = if len < cutoff { read_mini(start, len) } else { read(start, len) };
            if let Some(data) = data {
                streams.push((name, data));
            }
        }
        Some(Cfb { streams })
    }

    fn stream(&self, name: &str) -> Option<&[u8]> {
        self.streams.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, d)| d.as_slice())
    }
}

/// Whether `b` starts like an image file the image decoder reads.
fn is_image(b: &[u8]) -> bool {
    b.starts_with(b"\x89PNG\r\n\x1a\n") || b.starts_with(&[0xFF, 0xD8, 0xFF]) || b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") || is_bmp(b)
}

fn is_bmp(b: &[u8]) -> bool {
    b.starts_with(b"BM") && u32_at(b, 14).is_some_and(|h| (12..=124).contains(&h))
}

/// The image file in the object: its native data, another stream that is one, or its last
/// picture when that is a bitmap.
fn picture(cfb: &Cfb) -> Option<Vec<u8>> {
    if let Some(native) = cfb.stream("\u{1}Ole10Native") {
        // A 4-byte length, then the server's data: a whole file for Paint, a file with a header
        // of names before it for a package.
        let len = usize::try_from(u32_at(native, 0)?).ok()?;
        let body = native.get(4..)?;
        let body = body.get(..len.min(body.len()))?;
        if is_image(body) {
            return Some(body.to_vec());
        }
        let at = body
            .windows(8)
            .position(|w| w == b"\x89PNG\r\n\x1a\n")
            .or_else(|| body.windows(4).position(|w| w == [0xFF, 0xD8, 0xFF, 0xE0] || w == [0xFF, 0xD8, 0xFF, 0xE1]));
        if let Some(at) = at {
            return body.get(at..).map(<[u8]>::to_vec);
        }
    }
    if let Some((_, data)) = cfb.streams.iter().find(|(n, d)| !n.starts_with(['\u{1}', '\u{2}', '\u{3}', '\u{5}']) && is_image(d)) {
        return Some(data.clone());
    }
    cfb.streams.iter().filter(|(n, _)| n.starts_with("\u{2}OlePres")).find_map(|(_, d)| presentation_bitmap(d))
}

/// A BMP file from a presentation stream (`\x02OlePres000`, MS-OLEDS 2.3.4) that holds a device
/// independent bitmap (clipboard format CF_DIB); `None` for other pictures.
fn presentation_bitmap(p: &[u8]) -> Option<Vec<u8>> {
    const CF_DIB: u32 = 8;
    // The clipboard format: -1 then a standard format number (a name otherwise).
    if u32_at(p, 0)? != 0xFFFF_FFFF || u32_at(p, 4)? != CF_DIB {
        return None;
    }
    let device = usize::try_from(u32_at(p, 8)?).ok()?;
    // The target device, then aspect, index, advise flags, reserved, width, height and size.
    let at = 12usize.checked_add(device.saturating_sub(4))?;
    let at = if device == 0 { 12 } else { at };
    let size = usize::try_from(u32_at(p, at.checked_add(24)?)?).ok()?;
    let dib = p.get(at.checked_add(28)?..)?;
    let dib = dib.get(..size.min(dib.len()))?;
    bmp_from_dib(dib)
}

/// A BMP file: a file header put before a device independent bitmap.
fn bmp_from_dib(dib: &[u8]) -> Option<Vec<u8>> {
    let header = u32_at(dib, 0)?;
    if !(12..=124).contains(&header) {
        return None;
    }
    let (bits, compression, used) =
        if header == 12 { (u32::from(u16_at(dib, 10)?), 0, 0) } else { (u32::from(u16_at(dib, 14)?), u32_at(dib, 16)?, u32_at(dib, 32)?) };
    let entry = if header == 12 { 3 } else { 4 };
    let colours = if used != 0 {
        used
    } else if bits <= 8 {
        1 << bits
    } else {
        0
    };
    // Bit masks follow a 40-byte header for BI_BITFIELDS (3) and BI_ALPHABITFIELDS (6).
    let masks = match (header, compression) {
        (40, 3) => 12,
        (40, 6) => 16,
        _ => 0,
    };
    let offset = 14u32.checked_add(header)?.checked_add(masks)?.checked_add(colours.checked_mul(entry)?)?;
    let total = u32::try_from(dib.len().checked_add(14)?).ok()?;
    let mut out = Vec::with_capacity(dib.len() + 14);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&total.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(dib);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A compound file of 512-byte sectors holding `streams` (each in the regular sectors, padded
    /// to the 4096-byte cutoff so the mini stream is not needed).
    fn compound(streams: &[(&str, &[u8])]) -> Vec<u8> {
        const S: usize = 512;
        let mut sectors: Vec<Vec<u8>> = Vec::new();
        let mut fat: Vec<u32> = Vec::new();
        let put = |data: &[u8], fat: &mut Vec<u32>, sectors: &mut Vec<Vec<u8>>| -> u32 {
            let first = u32::try_from(sectors.len()).unwrap();
            let chunks: Vec<&[u8]> = data.chunks(S).collect();
            for (k, c) in chunks.iter().enumerate() {
                let mut s = c.to_vec();
                s.resize(S, 0);
                sectors.push(s);
                let n = u32::try_from(sectors.len()).unwrap();
                fat.push(if k + 1 == chunks.len() { END_OF_CHAIN } else { n });
            }
            first
        };
        let mut dir = Vec::new();
        let entry = |name: &str, kind: u8, start: u32, size: u32| {
            let mut e = vec![0u8; 128];
            let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
            for (k, u) in units.iter().enumerate() {
                e[2 * k..2 * k + 2].copy_from_slice(&u.to_le_bytes());
            }
            e[64..66].copy_from_slice(&u16::try_from(units.len() * 2).unwrap().to_le_bytes());
            e[66] = kind;
            e[116..120].copy_from_slice(&start.to_le_bytes());
            e[120..124].copy_from_slice(&size.to_le_bytes());
            e
        };
        dir.extend(entry("Root Entry", 5, END_OF_CHAIN, 0));
        for (name, data) in streams {
            let mut padded = data.to_vec();
            padded.resize(padded.len().max(4096), 0);
            let start = put(&padded, &mut fat, &mut sectors);
            dir.extend(entry(name, 2, start, u32::try_from(padded.len()).unwrap()));
        }
        let dir_start = put(&dir, &mut fat, &mut sectors);
        // One FAT sector, the last one.
        let fat_sector = u32::try_from(sectors.len()).unwrap();
        fat.push(0xFFFF_FFFD);
        let mut fs: Vec<u8> = fat.iter().flat_map(|v| v.to_le_bytes()).collect();
        assert!(fs.len() <= S);
        fs.resize(S, 0xFF);
        sectors.push(fs);
        let mut h = vec![0u8; S];
        h[..8].copy_from_slice(&SIGNATURE);
        h[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
        h[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
        h[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
        h[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
        h[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes());
        h[0x30..0x34].copy_from_slice(&dir_start.to_le_bytes());
        h[0x38..0x3C].copy_from_slice(&4096u32.to_le_bytes());
        h[0x3C..0x40].copy_from_slice(&END_OF_CHAIN.to_le_bytes());
        h[0x44..0x48].copy_from_slice(&END_OF_CHAIN.to_le_bytes());
        for k in 0..109 {
            let v = if k == 0 { fat_sector } else { 0xFFFF_FFFF };
            h[0x4C + 4 * k..0x50 + 4 * k].copy_from_slice(&v.to_le_bytes());
        }
        let mut out = h;
        for s in sectors {
            out.extend(s);
        }
        out
    }

    /// OLE2FRAME groups carrying `data` after a 128-byte header, in 127-byte 310 groups.
    fn frame(data: &[u8]) -> Vec<RawTag> {
        let mut all = vec![0x55u8; 128];
        all.extend_from_slice(data);
        let mut tags = vec![RawTag { code: 90, value: all.len().to_string() }];
        for c in all.chunks(127) {
            tags.push(RawTag { code: 310, value: c.iter().map(|b| format!("{b:02X}")).collect() });
        }
        tags
    }

    fn tiny_dib() -> Vec<u8> {
        // 1x1 24-bit bitmap: 40-byte header and one padded row.
        let mut d = vec![0u8; 40];
        d[0..4].copy_from_slice(&40u32.to_le_bytes());
        d[4..8].copy_from_slice(&1i32.to_le_bytes());
        d[8..12].copy_from_slice(&1i32.to_le_bytes());
        d[12..14].copy_from_slice(&1u16.to_le_bytes());
        d[14..16].copy_from_slice(&24u16.to_le_bytes());
        d.extend([10, 20, 30, 0]);
        d
    }

    #[test]
    fn paint_picture_is_its_native_bmp() {
        let bmp = bmp_from_dib(&tiny_dib()).unwrap();
        let mut native = u32::try_from(bmp.len()).unwrap().to_le_bytes().to_vec();
        native.extend(&bmp);
        let tags = frame(&compound(&[("\u{1}Ole10Native", &native)]));
        assert_eq!(ole_picture(&tags).unwrap(), bmp);
    }

    #[test]
    fn bitmap_presentation_is_used_without_native_image() {
        let dib = tiny_dib();
        let mut pres = Vec::new();
        for v in [0xFFFF_FFFFu32, 8, 4, 1, 0xFFFF_FFFF, 2, 0, 1, 1, u32::try_from(dib.len()).unwrap()] {
            pres.extend(v.to_le_bytes());
        }
        pres.extend(&dib);
        let tags = frame(&compound(&[("\u{1}Ole10Native", b"\x08\0\0\0notimage"), ("\u{2}OlePres000", &pres)]));
        let bmp = ole_picture(&tags).unwrap();
        assert!(bmp.starts_with(b"BM") && bmp.ends_with(&dib));
    }

    #[test]
    fn metafile_only_object_is_not_a_bitmap() {
        let mut pres = Vec::new();
        for v in [0xFFFF_FFFFu32, 14, 4, 1, 0xFFFF_FFFF, 2, 0, 1, 1, 4] {
            pres.extend(v.to_le_bytes());
        }
        let tags = frame(&compound(&[("\u{2}OlePres000", &pres)]));
        assert_eq!(ole_picture(&tags), Err(OleError::NotBitmap));
    }

    #[test]
    fn hostile_data_is_refused_without_panic() {
        let good = compound(&[("\u{1}Ole10Native", b"\x04\0\0\0abcd")]);
        // Every cut, and a byte flipped at each of the header's fields.
        for n in (0..good.len()).step_by(97) {
            let _ = ole_picture(&frame(&good[..n]));
        }
        for at in (0..0x200).step_by(2) {
            let mut bad = good.clone();
            bad[at] ^= 0xFF;
            let _ = ole_picture(&frame(&bad));
        }
        assert_eq!(ole_picture(&[RawTag { code: 310, value: "XYZ".into() }]), Err(OleError::NoData));
    }
}
