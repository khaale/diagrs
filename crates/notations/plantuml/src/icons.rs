use std::{collections::BTreeMap, sync::OnceLock};

use diagrs_core::rich_text::ImageSnapshot;

const INDEX: &str = include_str!("../assets/creole/index.tsv");
const PNGS: &[u8] = include_bytes!("../assets/creole/icons.bin");

fn catalog() -> &'static BTreeMap<&'static str, &'static [u8]> {
    static CATALOG: OnceLock<BTreeMap<&str, &[u8]>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        INDEX
            .lines()
            .map(|line| {
                let (name, range) = line.split_once('\t').unwrap();
                let (start, end) = range.split_once('\t').unwrap();
                let start: usize = start.parse().unwrap();
                let end: usize = end.parse().unwrap();
                (name, &PNGS[start..end])
            })
            .collect()
    })
}

pub(crate) fn load(key: &str) -> Option<ImageSnapshot> {
    Some(ImageSnapshot::png(*catalog().get(key)?, 32, 32))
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
