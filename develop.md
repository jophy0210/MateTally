# MateTally Developer Guide

Only the language part is written so far. Features: [roadmap.md](roadmap.md).

## Languages (i18n)

Never hard-code user-visible text in code. Use keys: `t("key")`.

- Language files live in `languages/`, one JSON file per language.
  `en-GB.json` is the base and fallback.
- JSON, UTF-8, flat dotted keys (e.g. `contacts.title`), one text per key.
- New language: copy `en-GB.json` to `<code>.json` and translate.
- Texts can use ICU MessageFormat: `"Hello, {name}"`,
  `"{count, plural, one {# contact} other {# contacts}}"`.
- Dates, numbers and money: use the locale formatter.
