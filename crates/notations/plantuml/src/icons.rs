use std::{collections::BTreeMap, sync::OnceLock};

use diagrs_core::rich_text::ImageSnapshot;

const INDEX: &str = include_str!("../assets/creole/index.tsv");
const UNICODE: &str = include_str!("../assets/creole/unicode.tsv");
const PNGS: &[u8] = include_bytes!("../assets/creole/icons.bin");

struct Artwork {
    bytes: &'static [u8],
    snapshot: OnceLock<ImageSnapshot>,
}

fn catalog() -> &'static BTreeMap<&'static str, Artwork> {
    static CATALOG: OnceLock<BTreeMap<&str, Artwork>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        INDEX
            .lines()
            .chain(UNICODE.lines())
            .map(|line| {
                let (name, range) = line.split_once('\t').unwrap();
                let (start, end) = range.split_once('\t').unwrap();
                let start: usize = start.parse().unwrap();
                let end: usize = end.parse().unwrap();
                (
                    name,
                    Artwork {
                        bytes: &PNGS[start..end],
                        snapshot: OnceLock::new(),
                    },
                )
            })
            .collect()
    })
}

pub(crate) fn load(key: &str) -> Option<ImageSnapshot> {
    let artwork = catalog().get(key)?;
    Some(
        artwork
            .snapshot
            .get_or_init(|| ImageSnapshot::png(artwork.bytes, 32, 32))
            .clone(),
    )
}

pub(crate) fn literal_emoji(ch: char) -> Option<ImageSnapshot> {
    if ch == '\u{23f1}' {
        static STOPWATCH: OnceLock<ImageSnapshot> = OnceLock::new();
        return Some(
            STOPWATCH
                .get_or_init(|| {
                    ImageSnapshot::svg(include_bytes!("../assets/creole/stopwatch.svg"))
                        .expect("validated local stopwatch symbol")
                })
                .clone(),
        );
    }
    (ch >= '\u{2300}')
        .then(|| load(&format!("u:{:x}", u32::from(ch))))
        .flatten()
}

pub(crate) fn named_icons() -> impl Iterator<Item = &'static str> {
    catalog().keys().filter_map(|name| name.strip_prefix("i:"))
}

pub(crate) fn emoji_block(block: &str) -> impl Iterator<Item = &'static str> + '_ {
    catalog().keys().filter_map(move |name| {
        let code = name.strip_prefix("e:")?;
        (code.starts_with(block)
            && code.len() == block.len() + 2
            && code.bytes().all(|ch| ch.is_ascii_hexdigit()))
        .then_some(code)
    })
}
