# Creole graphics

These are 32 px PNG rasterizations of the Emoji and Open Iconic assets shipped in
the pinned PlantUML 1.2026.2 JAR (bb8550d). Runtime lookup is in memory. The file
`index.tsv` maps numeric and named aliases to half-open byte ranges in `icons.bin`.
`unicode.tsv` records only the JAR’s canonical single-code-point entries for
literal text fallback.
`generate.py` reproduces the pack with the pinned JAR and `rsvg-convert`. The project-authored `stopwatch.svg`
is a separate fallback for literal U+23F1, which has no icon in the pack.

- Emoji artwork is from EmojiTwo and EmojiOne, and includes Twitter Twemoji
  artwork. Artwork copyright EmojiOne, EmojiTwo contributors, and Twitter, Inc.
  and other Twemoji contributors. Licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  [EmojiTwo credits and license](https://github.com/EmojiTwo/emojitwo/blob/master/LICENSE.md) ·
  [Twemoji credits and license](https://github.com/twitter/twemoji/blob/master/LICENSE-GRAPHICS)
- Open Iconic artwork is copyright 2014 Waybury under the
  [MIT icon license](Open-Iconic-LICENSE.txt).
