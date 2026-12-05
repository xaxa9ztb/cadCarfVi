//! Reads the cell values of one worksheet of an Excel workbook (.xlsx: Office Open XML in a ZIP
//! file) for DATALINK, written from the published ZIP and SpreadsheetML formats.
//!
//! Only what a table needs is read: each cell's shown value (shared and inline strings, numbers,
//! booleans, errors and the last computed result of a formula). Number formats are not applied,
//! so a date reads as its serial number. Every size comes from the file and is capped before
//! anything is allocated for it.

use miniz_oxide::inflate::decompress_to_vec_with_limit;

/// The most entries a workbook's ZIP directory may list.
const MAX_ENTRIES: usize = 20_000;
/// The most bytes one part may inflate to.
const MAX_PART: usize = 64 << 20;

/// The parts of a ZIP file: (name, compression method, compressed size, offset of the local header).
fn directory(zip: &[u8]) -> Result<Vec<(String, u16, usize, usize)>, String> {
    let u16_at = |i: usize| zip.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |i: usize| zip.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    // The end-of-directory record is in the last 64 KiB + 22 bytes (its comment is at most 64 KiB).
    let from = zip.len().saturating_sub(65_557);
    let end = (from..zip.len().saturating_sub(21)).rev().find(|&i| zip.get(i..i + 4) == Some(b"PK\x05\x06")).ok_or("not a ZIP file (no directory)")?;
    let count = u16_at(end + 10).ok_or("damaged ZIP directory")? as usize;
    let mut at = u32_at(end + 16).ok_or("damaged ZIP directory")?;
    if count > MAX_ENTRIES {
        return Err(format!("the workbook lists {count} parts, more than {MAX_ENTRIES}"));
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if zip.get(at..at + 4) != Some(b"PK\x01\x02") {
            return Err("damaged ZIP directory".into());
        }
        let method = u16_at(at + 10).ok_or("damaged ZIP directory")?;
        let size = u32_at(at + 20).ok_or("damaged ZIP directory")?;
        let name_len = u16_at(at + 28).ok_or("damaged ZIP directory")? as usize;
        let extra = u16_at(at + 30).ok_or("damaged ZIP directory")? as usize;
        let comment = u16_at(at + 32).ok_or("damaged ZIP directory")? as usize;
        let local = u32_at(at + 42).ok_or("damaged ZIP directory")?;
        let name = zip.get(at + 46..at + 46 + name_len).ok_or("damaged ZIP directory")?;
        out.push((String::from_utf8_lossy(name).into_owned(), method, size, local));
        at += 46 + name_len + extra + comment;
    }
    Ok(out)
}

/// The bytes of part `name`, or `None` when the workbook has no such part.
fn part(zip: &[u8], dir: &[(String, u16, usize, usize)], name: &str) -> Result<Option<Vec<u8>>, String> {
    let Some((_, method, size, local)) = dir.iter().find(|(n, ..)| n.eq_ignore_ascii_case(name)) else { return Ok(None) };
    let u16_at = |i: usize| zip.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    if zip.get(*local..local + 4) != Some(b"PK\x03\x04") {
        return Err(format!("{name}: damaged ZIP entry"));
    }
    let start = local + 30 + u16_at(local + 26).ok_or("damaged ZIP entry")? + u16_at(local + 28).ok_or("damaged ZIP entry")?;
    let data = zip.get(start..start.saturating_add(*size)).ok_or_else(|| format!("{name}: the ZIP file is cut short"))?;
    match method {
        0 if data.len() <= MAX_PART => Ok(Some(data.to_vec())),
        0 => Err(format!("{name} is larger than {} MiB", MAX_PART >> 20)),
        8 => decompress_to_vec_with_limit(data, MAX_PART).map(Some).map_err(|_| format!("{name} can't be inflated or is larger than {} MiB", MAX_PART >> 20)),
        m => Err(format!("{name} uses ZIP compression method {m}, which can't be read")),
    }
}

// ---------------------------------------------------------------- a small XML reader

/// One piece of an XML document: a start (or empty) tag with its attributes, an end tag, or text.
enum Piece<'a> {
    Start { name: &'a str, attrs: &'a str, empty: bool },
    End(&'a str),
    Text(&'a str),
}

/// The pieces of `xml`, skipping the declaration, comments, processing instructions and CDATA
/// markers (CDATA text is kept as text).
fn pieces(xml: &str) -> impl Iterator<Item = Piece<'_>> {
    let mut rest = xml;
    std::iter::from_fn(move || {
        loop {
            if rest.is_empty() {
                return None;
            }
            if let Some(after) = rest.strip_prefix('<') {
                if let Some(body) = after.strip_prefix("![CDATA[") {
                    let end = body.find("]]>").unwrap_or(body.len());
                    rest = body.get(end + 3..).unwrap_or("");
                    return Some(Piece::Text(&body[..end]));
                }
                if after.starts_with('?') || after.starts_with('!') {
                    let end = if after.starts_with("!--") { after.find("-->").map(|i| i + 3) } else { after.find('>').map(|i| i + 1) };
                    rest = end.and_then(|e| after.get(e..)).unwrap_or("");
                    continue;
                }
                let end = after.find('>').unwrap_or(after.len());
                let tag = &after[..end];
                rest = after.get(end + 1..).unwrap_or("");
                if let Some(name) = tag.strip_prefix('/') {
                    return Some(Piece::End(local(name.trim())));
                }
                let empty = tag.ends_with('/');
                let tag = tag.trim_end_matches('/');
                let split = tag.find(|c: char| c.is_whitespace()).unwrap_or(tag.len());
                return Some(Piece::Start { name: local(&tag[..split]), attrs: &tag[split..], empty });
            }
            let end = rest.find('<').unwrap_or(rest.len());
            let text = &rest[..end];
            rest = &rest[end..];
            return Some(Piece::Text(text));
        }
    })
}

/// A name without its namespace prefix.
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Attribute `key` (without namespace prefix) of a tag's attribute text, decoded.
fn attr(attrs: &str, key: &str) -> Option<String> {
    let mut rest = attrs;
    while let Some(eq) = rest.find('=') {
        let name = local(rest[..eq].trim());
        let after = rest[eq + 1..].trim_start();
        let quote = after.chars().next()?;
        if quote != '"' && quote != '\'' {
            return None;
        }
        let body = &after[1..];
        let close = body.find(quote)?;
        if name == key {
            return Some(decode(&body[..close]));
        }
        rest = &body[close + 1..];
    }
    None
}

/// Text with XML's five named entities and numeric character references decoded.
fn decode(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(semi) = after.find(';').filter(|n| *n <= 10) else {
            out.push('&');
            rest = after;
            continue;
        };
        let ent = &after[..semi];
        let c = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => ent
                .strip_prefix("#x")
                .or_else(|| ent.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &after[semi + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------- the workbook

/// The shared strings table: each `<si>`'s text runs joined (phonetic runs left out).
fn shared_strings(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut current, mut in_si, mut in_t, mut in_rph) = (String::new(), false, false, false);
    for p in pieces(xml) {
        match p {
            Piece::Start { name: "si", empty, .. } => {
                current.clear();
                in_si = !empty;
                if empty {
                    out.push(String::new());
                }
            }
            Piece::Start { name: "rPh", empty: false, .. } => in_rph = true,
            Piece::End("rPh") => in_rph = false,
            Piece::Start { name: "t", empty: false, .. } => in_t = true,
            Piece::End("t") => in_t = false,
            Piece::Text(t) if in_si && in_t && !in_rph => current.push_str(&decode(t)),
            Piece::End("si") => {
                out.push(std::mem::take(&mut current));
                in_si = false;
            }
            _ => {}
        }
    }
    out
}

/// The zero-based (row, column) of a cell reference such as `B3`.
fn cell_ref(r: &str) -> Option<(usize, usize)> {
    let letters = r.chars().take_while(char::is_ascii_alphabetic).count();
    if letters == 0 || letters > 3 {
        return None;
    }
    let col = r[..letters].chars().fold(0usize, |n, c| n * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1));
    let row: usize = r[letters..].parse().ok()?;
    Some((row.checked_sub(1)?, col - 1))
}

/// A worksheet's shown values, rows of strings, at most `max_rows` x `max_cols`.
fn sheet_cells(xml: &str, strings: &[String], max_rows: usize, max_cols: usize) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let (mut row, mut col) = (0usize, 0usize);
    let mut kind = String::new();
    let mut at: Option<(usize, usize)> = None;
    let (mut in_v, mut in_t, mut value) = (false, false, String::new());
    for p in pieces(xml) {
        match p {
            Piece::Start { name: "row", attrs, .. } => {
                row = attr(attrs, "r").and_then(|r| r.parse::<usize>().ok()).and_then(|r| r.checked_sub(1)).unwrap_or(row);
                col = 0;
            }
            Piece::End("row") => {
                row += 1;
            }
            Piece::Start { name: "c", attrs, empty } => {
                let pos = attr(attrs, "r").and_then(|r| cell_ref(&r)).unwrap_or((row, col));
                (row, col) = pos;
                kind = attr(attrs, "t").unwrap_or_default();
                value.clear();
                at = (!empty).then_some(pos);
                col += 1;
            }
            Piece::Start { name: "v", empty: false, .. } => in_v = true,
            Piece::End("v") => in_v = false,
            Piece::Start { name: "t", empty: false, .. } => in_t = true,
            Piece::End("t") => in_t = false,
            Piece::Text(t) if at.is_some() && (in_v || (in_t && kind == "inlineStr")) => value.push_str(&decode(t)),
            Piece::End("c") => {
                let Some((r, c)) = at.take() else { continue };
                let shown = match kind.as_str() {
                    "s" => value.trim().parse::<usize>().ok().and_then(|i| strings.get(i)).cloned().unwrap_or_default(),
                    "b" => if value.trim() == "1" { "TRUE".into() } else { "FALSE".into() },
                    _ => std::mem::take(&mut value),
                };
                if r < max_rows && c < max_cols && !shown.is_empty() {
                    if rows.len() <= r {
                        rows.resize_with(r + 1, Vec::new);
                    }
                    if let Some(cells) = rows.get_mut(r) {
                        if cells.len() <= c {
                            cells.resize(c + 1, String::new());
                        }
                        cells[c] = shown;
                    }
                }
            }
            _ => {}
        }
    }
    rows
}

/// The part name of worksheet `sheet` (its name, any case; `None`: the first sheet), from the
/// workbook and its relationships.
fn sheet_part(workbook: &str, rels: &str, sheet: Option<&str>) -> Result<String, String> {
    let sheets: Vec<(String, String)> = pieces(workbook)
        .filter_map(|p| match p {
            Piece::Start { name: "sheet", attrs, .. } => Some((attr(attrs, "name").unwrap_or_default(), attr(attrs, "id")?)),
            _ => None,
        })
        .collect();
    let (_, id) = match sheet {
        Some(want) => sheets.iter().find(|(n, _)| n.eq_ignore_ascii_case(want)).ok_or_else(|| {
            let names: Vec<&str> = sheets.iter().map(|(n, _)| n.as_str()).collect();
            format!("the workbook has no sheet \"{want}\" (sheets: {})", names.join(", "))
        })?,
        None => sheets.first().ok_or("the workbook has no sheets")?,
    };
    let target = pieces(rels)
        .find_map(|p| match p {
            Piece::Start { name: "Relationship", attrs, .. } if attr(attrs, "Id").as_deref() == Some(id) => attr(attrs, "Target"),
            _ => None,
        })
        .ok_or("the workbook's sheet has no part")?;
    let target = target.replace('\\', "/");
    Ok(match target.strip_prefix('/') {
        Some(abs) => abs.to_string(),
        None => format!("xl/{target}"),
    })
}

/// Whether `bytes` look like a ZIP file (an .xlsx workbook is one).
pub(crate) fn is_zip(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
}

/// The shown values of worksheet `sheet` (by name; `None`: the first) of the workbook `zip`.
pub(crate) fn read(zip: &[u8], sheet: Option<&str>, max_rows: usize, max_cols: usize) -> Result<Vec<Vec<String>>, String> {
    let dir = directory(zip)?;
    let text = |name: &str| -> Result<Option<String>, String> { Ok(part(zip, &dir, name)?.map(|b| String::from_utf8_lossy(&b).into_owned())) };
    let workbook = text("xl/workbook.xml")?.ok_or("not an Excel workbook (no xl/workbook.xml)")?;
    let rels = text("xl/_rels/workbook.xml.rels")?.unwrap_or_default();
    let name = sheet_part(&workbook, &rels, sheet)?;
    let strings = text("xl/sharedStrings.xml")?.map(|x| shared_strings(&x)).unwrap_or_default();
    let xml = text(&name)?.ok_or_else(|| format!("the workbook has no part {name}"))?;
    Ok(sheet_cells(&xml, &strings, max_rows, max_cols))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A ZIP file of stored (uncompressed) parts, as a test workbook.
    pub(crate) fn stored_zip(parts: &[(&str, &str)]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, body) in parts {
            let offset = out.len() as u32;
            let (n, b) = (name.as_bytes(), body.as_bytes());
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            out.extend_from_slice(&(b.len() as u32).to_le_bytes());
            out.extend_from_slice(&(b.len() as u32).to_le_bytes());
            out.extend_from_slice(&(n.len() as u16).to_le_bytes());
            out.extend_from_slice(&[0, 0]);
            out.extend_from_slice(n);
            out.extend_from_slice(b);
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            central.extend_from_slice(&(b.len() as u32).to_le_bytes());
            central.extend_from_slice(&(b.len() as u32).to_le_bytes());
            central.extend_from_slice(&(n.len() as u16).to_le_bytes());
            central.extend_from_slice(&[0; 12]);
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(n);
        }
        let at = out.len() as u32;
        out.extend_from_slice(&central);
        out.extend_from_slice(b"PK\x05\x06\0\0\0\0");
        out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
        out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
        out.extend_from_slice(&(central.len() as u32).to_le_bytes());
        out.extend_from_slice(&at.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out
    }

    pub(crate) fn workbook() -> Vec<u8> {
        stored_zip(&[
            (
                "xl/workbook.xml",
                r#"<?xml version="1.0"?><workbook xmlns:r="x"><sheets><sheet name="Notes" sheetId="1" r:id="rId1"/><sheet name="Gi&#225; th&#224;nh" sheetId="2" r:id="rId2"/></sheets></workbook>"#,
            ),
            (
                "xl/_rels/workbook.xml.rels",
                r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="/xl/worksheets/sheet2.xml"/></Relationships>"#,
            ),
            ("xl/sharedStrings.xml", r#"<sst><si><t>Hạng mục</t></si><si><r><t>Thép </t></r><r><t>&amp; bê tông</t></r><rPh><t>x</t></rPh></si></sst>"#),
            ("xl/worksheets/sheet1.xml", r#"<worksheet><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>note</t></is></c></row></sheetData></worksheet>"#),
            (
                "xl/worksheets/sheet2.xml",
                r#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1"><v>12.5</v></c></row><row r="3"><c r="B3" t="s"><v>1</v></c><c r="C3"><f>C1*2</f><v>25</v></c><c r="D3" t="b"><v>1</v></c></row></sheetData></worksheet>"#,
            ),
        ])
    }

    #[test]
    fn reads_the_named_sheet_with_strings_numbers_formula_results_and_gaps() {
        let rows = read(&workbook(), Some("giá thành"), 100, 100).unwrap();
        assert_eq!(rows[0], ["Hạng mục", "", "12.5"]);
        assert!(rows[1].is_empty(), "row 2 is empty");
        assert_eq!(rows[2], ["", "Thép & bê tông", "25", "TRUE"]);
        assert_eq!(read(&workbook(), None, 100, 100).unwrap(), [["note"]]);
        assert!(read(&workbook(), Some("Missing"), 100, 100).unwrap_err().contains("Notes"));
    }

    #[test]
    fn caps_and_hostile_input_never_panic() {
        assert_eq!(read(&workbook(), Some("Giá thành"), 1, 2).unwrap(), [["Hạng mục"]]);
        let wb = workbook();
        for cut in [0, 3, 10, 40, wb.len() / 2, wb.len() - 30, wb.len() - 1] {
            let _ = read(&wb[..cut], None, 10, 10);
        }
        let mut bad = wb.clone();
        let n = bad.len();
        bad[n - 6..n - 2].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(read(&bad, None, 10, 10).is_err());
        assert!(read(b"PK\x03\x04 nothing else", None, 10, 10).is_err());
        assert_eq!(cell_ref("AB12"), Some((11, 27)));
        assert_eq!(cell_ref("A0"), None);
    }
}
