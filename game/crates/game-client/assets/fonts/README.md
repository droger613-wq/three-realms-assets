# Font
`noto-sans-tc-subset.ttf` is a subset of Noto Sans CJK TC (Regular),
containing only glyphs used by the zh-TW locale plus ASCII/punctuation.
Noto fonts are licensed under the SIL Open Font License 1.1
(https://openfontlicense.org). Regenerate when adding locale text with
new glyphs: collect characters from assets/i18n/zh-TW.json and run
fontTools subset on NotoSansCJK-Regular.ttc (--font-number=3 for TC).
