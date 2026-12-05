//! Text written for the old Vietnamese 8-bit fonts, shown without those fonts.
//!
//! Before Unicode, Vietnamese drawings were typed in TCVN3 (TCVN 5712:1993 VN3, the "ABC"
//! fonts: `.VnTime`, `vnromans.shx`, …) or in VNI (`VNI-Times`, `vni-romans.shx`, …). The text
//! is stored as Latin-1 bytes and only reads as Vietnamese through a font drawn for that
//! encoding: `Tr­êng §¹i häc` in a TCVN3 font, `Tröôøng Ñaïi hoïc` in a VNI font, both
//! "Trường Đại học". Those fonts belong to their makers and are not shipped. When a drawing
//! names one and this computer doesn't have it, [`crate::TextFont::resolve_style`] recodes the
//! text to Unicode with [`decode`] and draws it with an open font that has every Vietnamese
//! letter, so it still reads correctly. With the real font present, nothing changes.
//!
//! The encodings are recognised by font name only ([`encoding_for`]); text that already holds
//! Unicode Vietnamese letters is left as it is.

use std::borrow::Cow;

/// An 8-bit Vietnamese encoding a legacy font draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// TCVN3 (ABC). `upper`: an all-capitals font (`.VnTimeH`, `vntimeh.shx`), which draws
    /// every letter as a capital.
    Tcvn3 { upper: bool },
    /// VNI: a base letter followed by a mark character.
    Vni,
}

/// File stems of the VNI TrueType fonts (`VTIMESN.TTF` is `VNI-Times`).
const VNI_STEMS: &[&str] =
    &["vtimes", "vhelve", "vhelvc", "vavo", "vaptim", "vbodon", "vbookm", "vcent", "vcouri", "vgaram", "vpala", "vswis", "vunive", "vnaround"];

/// The encoding of the legacy Vietnamese font `name` (a family such as `.VnTime` or `VNI-Times`,
/// or a file name such as `vnromans.shx` or `VHARIAL.TTF`), or `None` for other fonts.
pub fn encoding_for(name: &str) -> Option<Encoding> {
    let name = name.trim();
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name).to_ascii_lowercase();
    let stem = match file.rsplit_once('.') {
        Some((s, ext)) if !s.is_empty() && matches!(ext, "shx" | "ttf" | "otf" | "ttc") => s,
        _ => file.as_str(),
    };
    if stem.contains("vni") || VNI_STEMS.iter().any(|p| stem.starts_with(p)) {
        return Some(Encoding::Vni);
    }
    // `.VnTime`, `.VnArialH`: the TCVN3 families all start with ".Vn".
    if let Some(family) = stem.strip_prefix(".vn") {
        return Some(Encoding::Tcvn3 { upper: family.ends_with('h') });
    }
    // TCVN3 font files: `vntime.ttf`, `vhtime.ttf` (capitals), `vnromans.shx`, `tcvn3simple.shx`,
    // `romansvn.shx`, `abcroman.shx`. Short names (`vn.shx`, `vnh.shx`) are big fonts, which
    // carry no text encoding of their own.
    let tcvn3 = stem.len() > 3 && (stem.contains("vn") || stem.starts_with("abc"));
    let capitals_file = stem.len() > 3 && stem.starts_with("vh") && !stem.contains("vn");
    if !tcvn3 && !capitals_file {
        return None;
    }
    let upper = capitals_file || stem.len() > 4 && (stem.ends_with('h') || stem.ends_with("h1"));
    Some(Encoding::Tcvn3 { upper })
}

/// Whether `s` already holds Vietnamese letters as Unicode (so it was not typed in a legacy
/// encoding).
fn has_unicode_vietnamese(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            u32::from(c),
            0x0102 | 0x0103 | 0x0110 | 0x0111 | 0x0128 | 0x0129 | 0x0168 | 0x0169 | 0x01A0 | 0x01A1 | 0x01AF | 0x01B0 | 0x1EA0..=0x1EF9
        )
    })
}

/// `s`, typed in `enc`, as Unicode. Text with Unicode Vietnamese letters, or without any byte
/// the encoding changes, comes back as it is.
pub fn decode(s: &str, enc: Encoding) -> Cow<'_, str> {
    if has_unicode_vietnamese(s) {
        return Cow::Borrowed(s);
    }
    match enc {
        Encoding::Tcvn3 { upper } => {
            if !upper && !s.chars().any(|c| tcvn3(c).is_some()) {
                return Cow::Borrowed(s);
            }
            let out: String = s.chars().map(|c| tcvn3(c).unwrap_or(c)).collect();
            Cow::Owned(if upper { out.to_uppercase() } else { out })
        }
        Encoding::Vni => {
            if !s.chars().any(|c| vni_letter(c).is_some() || vni_mark(c).is_some()) {
                return Cow::Borrowed(s);
            }
            Cow::Owned(decode_vni(s))
        }
    }
}

/// The letter a TCVN3 font draws for the Latin-1 character `c`, when it differs.
fn tcvn3(c: char) -> Option<char> {
    const LETTERS: [char; 14] = ['Ă', 'Â', 'Ê', 'Ô', 'Ơ', 'Ư', 'Đ', 'ă', 'â', 'ê', 'ô', 'ơ', 'ư', 'đ'];
    // Toned vowels from 0xB5: five per vowel, in the order grave, hook, tilde, acute, dot below;
    // '\0' marks a code the encoding leaves to Latin-1.
    const TONED: &str = "àảãáạ\0ằẳẵắ\0\0\0\0\0\0\0ặầẩẫấậè\0ẻẽéẹềểễếệìỉ\0\0\0ĩíịò\0ỏõóọồổỗốộờởỡớợù\0ủũúụừửữứựỳỷỹýỵ";
    let n = u32::from(c);
    match n {
        0xA1..=0xAE => LETTERS.get((n - 0xA1) as usize).copied(),
        0xB5..=0xFE => TONED.chars().nth((n - 0xB5) as usize).filter(|&t| t != '\0'),
        _ => None,
    }
}

/// A VNI character that stands for a whole letter.
fn vni_letter(c: char) -> Option<char> {
    Some(match c {
        'ñ' => 'đ',
        'Ñ' => 'Đ',
        'ö' => 'ư',
        'Ö' => 'Ư',
        'ô' => 'ơ',
        'Ô' => 'Ơ',
        'æ' => 'ỉ',
        'Æ' => 'Ỉ',
        'ó' => 'ĩ',
        'Ó' => 'Ĩ',
        'ò' => 'ị',
        'Ò' => 'Ị',
        'î' => 'ỵ',
        'Î' => 'Ỵ',
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Plain,
    Circumflex,
    Breve,
}

/// Tones in [`toned`]'s order; `None` = no tone.
type Tone = Option<usize>;

/// A VNI mark character: the vowel shape and the tone it adds to the letter before it.
fn vni_mark(c: char) -> Option<(Shape, Tone)> {
    Some(match c.to_lowercase().next().unwrap_or(c) {
        'ù' => (Shape::Plain, Some(0)),
        'ø' => (Shape::Plain, Some(1)),
        'û' => (Shape::Plain, Some(2)),
        'õ' => (Shape::Plain, Some(3)),
        'ï' => (Shape::Plain, Some(4)),
        'â' => (Shape::Circumflex, None),
        'á' => (Shape::Circumflex, Some(0)),
        'à' => (Shape::Circumflex, Some(1)),
        'å' => (Shape::Circumflex, Some(2)),
        'ã' => (Shape::Circumflex, Some(3)),
        'ä' => (Shape::Circumflex, Some(4)),
        'ê' => (Shape::Breve, None),
        'é' => (Shape::Breve, Some(0)),
        'è' => (Shape::Breve, Some(1)),
        'ú' => (Shape::Breve, Some(2)),
        'ü' => (Shape::Breve, Some(3)),
        'ë' => (Shape::Breve, Some(4)),
        _ => return None,
    })
}

/// `base` with a tone (0 acute, 1 grave, 2 hook, 3 tilde, 4 dot below), keeping its case.
fn toned(base: char, tone: usize) -> Option<char> {
    const VOWELS: [(char, &str); 12] = [
        ('a', "áàảãạ"),
        ('ă', "ắằẳẵặ"),
        ('â', "ấầẩẫậ"),
        ('e', "éèẻẽẹ"),
        ('ê', "ếềểễệ"),
        ('i', "íìỉĩị"),
        ('o', "óòỏõọ"),
        ('ô', "ốồổỗộ"),
        ('ơ', "ớờởỡợ"),
        ('u', "úùủũụ"),
        ('ư', "ứừửữự"),
        ('y', "ýỳỷỹỵ"),
    ];
    let lower = base.to_lowercase().next()?;
    let t = VOWELS.iter().find(|(v, _)| *v == lower)?.1.chars().nth(tone)?;
    Some(if base.is_uppercase() { t.to_uppercase().next()? } else { t })
}

/// `base` reshaped (`a` → `â`, `a` → `ă`), keeping its case.
fn reshaped(base: char, shape: Shape) -> Option<char> {
    let r = match (base.to_lowercase().next()?, shape) {
        (b, Shape::Plain) => b,
        ('a', Shape::Circumflex) => 'â',
        ('e', Shape::Circumflex) => 'ê',
        ('o', Shape::Circumflex) => 'ô',
        ('a', Shape::Breve) => 'ă',
        _ => return None,
    };
    Some(if base.is_uppercase() { r.to_uppercase().next()? } else { r })
}

fn decode_vni(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if let Some((shape, tone)) = vni_mark(c) {
            let joined = out.chars().next_back().and_then(|prev| {
                let r = reshaped(prev, shape)?;
                tone.map_or(Some(r), |t| toned(r, t))
            });
            if let Some(j) = joined {
                out.pop();
                out.push(j);
                continue;
            }
        }
        out.push(vni_letter(c).unwrap_or(c));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcvn3_text_reads_as_vietnamese() {
        let enc = encoding_for("vnromans.shx").unwrap();
        assert_eq!(decode("Tr\u{AD}êng §¹i häc X©y dùng - MÆt b»ng tû lÖ 1:100", enc), "Trường Đại học Xây dựng - Mặt bằng tỷ lệ 1:100");
        assert_eq!(decode("Chñ ®Çu t\u{AD}: C«ng ty NguyÔn", enc), "Chủ đầu tư: Công ty Nguyễn");
    }

    #[test]
    fn capitals_font_draws_capitals() {
        let enc = encoding_for(".VnTimeH").unwrap();
        assert_eq!(decode("MÆt c¾t a-a", enc), "MẶT CẮT A-A");
        assert_eq!(encoding_for(".VnTime"), Some(Encoding::Tcvn3 { upper: false }));
    }

    #[test]
    fn vni_text_reads_as_vietnamese() {
        let enc = encoding_for("VNI-Times").unwrap();
        assert_eq!(decode("Tröôøng Ñaïi hoïc Ñaø Naüng, Vieät Nam", enc), "Trường Đại học Đà Nẵng, Việt Nam");
        assert_eq!(decode("ñöôïc chæ hoaëc kyõ thuaät", enc), "được chỉ hoặc kỹ thuật");
        assert_eq!(decode("TRÖÔØNG", enc), "TRƯỜNG");
    }

    #[test]
    fn unicode_text_is_left_alone() {
        let s = "Trường Đại học";
        assert!(matches!(decode(s, Encoding::Tcvn3 { upper: false }), Cow::Borrowed(_)));
        assert!(matches!(decode(s, Encoding::Vni), Cow::Borrowed(_)));
    }

    #[test]
    fn other_fonts_have_no_legacy_encoding() {
        for name in ["romans.shx", "Arial", "txt.shx", "simplex", "vn.shx", "Be Vietnam Pro", "Times New Roman"] {
            assert_eq!(encoding_for(name), None, "{name}");
        }
    }
}
