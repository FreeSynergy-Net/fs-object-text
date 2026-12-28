# Changelog

## Unreleased

- Module `words` behind the feature `words` (the language tag crate and the registry crate become optional dependencies): the words of FreeSynergy moved from the words crate of the object workspace (about 860 lines: language chain, `Translated`, `TextId`, `Args`, `Words`, `Said`, the live language, date names, the week start) with its rows (`tests/words_*.rs`). Without the feature the crate depends on `fs-object` only. Prepared with the help of an AI assistant (Claude).
- First version: the kind `text` (`TextKind`, `Text`, `TextProblem`): one untagged language or several tagged ones inside one object, the canonical section form, limits 1 MiB and 64 languages, masked `Debug`. Declaration: Sensitive, owner, AI read (with the owner's consent per record, no consent by default). Prepared with the help of an AI assistant (Claude).
