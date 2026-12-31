use bulanci_core::arena::{content, map::Map};
use std::sync::OnceLock;

struct Labels {
    name: String,
    short: String,
    slug: String,
}

#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Debug)]
enum Rank {
    Exact,
    Prefix,
    Phrase,
    Words,
    File,
}

impl Labels {
    fn new(name: &str, short: &str, slug: &str) -> Self {
        Self {
            name: fold_map_name(name),
            short: fold_map_name(short),
            slug: fold_map_name(slug),
        }
    }

    fn rank(&self, phrase: &str) -> Option<Rank> {
        let titles = [self.name.as_str(), self.short.as_str()];
        if phrase.is_empty() || titles.contains(&phrase) || self.slug == phrase {
            Some(Rank::Exact)
        } else if titles.iter().any(|label| label.starts_with(phrase)) {
            Some(Rank::Prefix)
        } else if titles.iter().any(|label| label.contains(phrase)) {
            Some(Rank::Phrase)
        } else if phrase
            .split_whitespace()
            .all(|word| titles.iter().any(|label| label.contains(word)))
        {
            Some(Rank::Words)
        } else if phrase
            .split_whitespace()
            .all(|word| self.slug.contains(word))
        {
            Some(Rank::File)
        } else {
            None
        }
    }
}

pub(super) fn find_maps(query: &str) -> Vec<u8> {
    static LABELS: OnceLock<Vec<Labels>> = OnceLock::new();
    let labels = LABELS.get_or_init(|| {
        (0..Map::count())
            .map(|id| {
                let map = content::info(id);
                Labels::new(&map.name, &map.short_name, &map.slug)
            })
            .collect()
    });
    let text = fold_map_name(query);
    let mut slot = None;
    let mut terms = Vec::new();
    for word in text.split_whitespace() {
        match word.strip_prefix('#') {
            Some("") => (),
            Some(raw) => {
                let Ok(id) = raw.parse::<u8>() else {
                    return Vec::new();
                };
                if slot.replace(id).is_some_and(|prior| prior != id) {
                    return Vec::new();
                }
            }
            None => terms.push(word),
        }
    }
    let phrase = terms.join(" ");
    let mut results: Vec<_> = (0..Map::count())
        .filter(|&id| slot.is_none_or(|n| n == id))
        .filter_map(|id| Some((labels[usize::from(id)].rank(&phrase)?, id)))
        .collect();
    results.sort_unstable();
    results.into_iter().map(|(_, id)| id).collect()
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
    fn digits_in_a_file_name_do_not_complete_the_wrong_title() {
        let other = Labels::new("Bludiště smrti", "", "eap_2006");
        let target = Labels::new("Bludiště 2", "", "eap_1578");
        assert_eq!(other.rank("bludiste 2"), None);
        assert_eq!(target.rank("bludiste 2"), Some(Rank::Exact));
        assert_eq!(other.rank("bludiste"), Some(Rank::Prefix));
        assert_eq!(other.rank("2006"), Some(Rank::File));
        assert_eq!(find_maps("#0 #1"), Vec::<u8>::new());
        assert_eq!(find_maps("#255"), Vec::<u8>::new());
    }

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
