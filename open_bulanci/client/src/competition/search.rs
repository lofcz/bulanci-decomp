use bulanci_core::arena::{content, map::Map};
use std::sync::OnceLock;

pub(super) fn find_maps(query: &str) -> Vec<u8> {
    static LABELS: OnceLock<Vec<String>> = OnceLock::new();
    let labels = LABELS.get_or_init(|| {
        (0..Map::count())
            .map(|id| {
                let map = content::info(id);
                fold_map_name(&format!("{} {} {}", map.name, map.title(), map.slug))
            })
            .collect()
    });
    let text = fold_map_name(query);
    (0..Map::count())
        .filter(|&id| {
            text.split_whitespace()
                .all(|word| match word.strip_prefix('#') {
                    Some(s) if !s.is_empty() => s.parse::<u8>() == Ok(id),
                    Some(_) => true,
                    None => labels[usize::from(id)].contains(word),
                })
        })
        .collect()
}

pub(super) fn fold_map_name(input: &str) -> String {
    input
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !matches!(c, '\u{0300}'..='\u{036f}'))
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ă' | 'ą' | 'ã' | 'å' => 'a',
            'ć' | 'č' | 'ç' => 'c',
            'ď' | 'đ' => 'd',
            'é' | 'ě' | 'ë' | 'è' | 'ê' | 'ę' => 'e',
            'í' | 'ï' | 'î' | 'ì' => 'i',
            'ľ' | 'ĺ' | 'ł' => 'l',
            'ň' | 'ń' | 'ñ' => 'n',
            'ó' | 'ô' | 'ö' | 'ò' | 'ő' | 'õ' | 'ø' => 'o',
            'ř' | 'ŕ' => 'r',
            'š' | 'ś' | 'ş' => 's',
            'ť' | 'ţ' => 't',
            'ú' | 'ů' | 'ü' | 'ù' | 'û' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ž' | 'ź' | 'ż' => 'z',
            '-' | '_' => ' ',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_accepts_local_titles_and_plain_keyboards() {
        for (input, plain) in [
            ("Prádelna nad městem", "pradelna nad mestem"),
            ("PEŘINOVÝ_HRAD", "perinovy hrad"),
            ("Pols\u{030C}tářový-háj", "polstarovy haj"),
            ("SKLAD SNŮ", "sklad snu"),
            ("eap_003C2CaE", "eap 003c2cae"),
        ] {
            assert_eq!(fold_map_name(input), plain);
        }
    }
}
