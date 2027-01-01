# fs-object-text

The text (the prose of one thing: a block of a document, a description) as a value kind of the object contract (`fs-object`). The crate brings the kind `TextKind`, its value type `Text` and its refusal `TextProblem`. An object is made only through the contract: `Object::<TextKind>::make(id, "The words.")`.

One language with no tag, or several languages INSIDE the same object: one entry per language tag, never one object per language. The canonical text of several languages is a list of sections, each a header line `@@ <language tag>` and its content, in the order of the tags. The markup (the inline CommonMark subset) is part of the content and is read by a format, not here.

The kind declares: marking `Sensitive`, sight owner, AI ceiling read, with the owner's consent per record and no consent by default (the strict floor: a container can only be stricter, never weaker or wider; a wider reader comes per record through the share and the door). A change of any of them is a change of the kind (the golden row in `tests/declaration.rs`). Limits: 1 MiB, 64 languages.

The feature `words` adds the module `words` (language chain, `Words`, `Said`, date names, week start); it needs the language tag crate only (the live language view is in its own crate of the languages module).

Not here: layers (comments, suggestions), the markup, language names, the media type. The crate depends on `fs-object` only. It is a value kind, not a file format.

AI participation: written with Claude Sonnet 5.5.
