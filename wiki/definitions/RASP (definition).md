---
type: definition
kind: object
summary: RASP is a programming language for the transformer encoder, whose programs compose elementwise operations on sequences with select, aggregate and selector_width and return a sequence of the same length as the input.
source: "[[weiss2021thinking]]"
locator: "Section 3"
review: draft
---

**RASP** (Restricted Access Sequence Processing Language) is a programming language whose values are *sequence operators* (s-ops): functions that take an input sequence and return an output sequence of the same length. A program is a composition of elementwise operations and three primitives. Elementwise operations apply the usual arithmetic and boolean operators position by position, and a constant is an s-op that broadcasts one value at every position. A **selector** is built by `select` from two s-ops, the keys and the queries, and a predicate over pairs of values; it is a matrix with a row for each query position and a column for each key position, and its entry says whether the predicate holds of that pair. `aggregate` takes a selector and an s-op and returns, at each position, the average of the values the selector marks in that row, with a value passed through unchanged when it is the only one selected and a default value where none is. `selector_width` takes a selector and returns the number of columns selected in each row. The built-in s-ops are `tokens`, `indices` and `length`, and a program has no input-dependent loop: its number of sequential steps is fixed by its text.

```quote
RASP contains a small set of primitives and operations built around the core task of manipulating sequence processing functions referred to as s-ops (sequence operators), functions that take in an input sequence and return an output sequence of the same length. [...] For these compositions, the functions select (creating selection matrices called selectors), aggregate (collapsing selectors and s-ops into a new s-ops), and selector_width (creating an s-op from a selector) are provided, along with several elementwise operators reflecting the feed-forward sublayers of a transformer.
```

## Remarks

- The language is defined for the transformer *encoder*: the paper's selectors are not masked, so a position may draw on any other position, before it or after it. The decoder-only variant that [[zhou2023what]] uses for length generalization is the restricted language [[RASP-L program|RASP-L]].
- The paper defines RASP by its operations and examples rather than by a formal semantics, and it provides a read-evaluate-print loop, a cheat sheet and replication code at the address it gives (Section 1).
- `selector_width` is not a primitive of the compiled model: the paper implements it from `select` and `aggregate`, at the cost of one or two selectors depending on whether the input carries a beginning-of-sequence token (Appendix B.1).
- The paper notes that elementwise operations are not restricted in any meaningful way, since a feed-forward sublayer can approximate any Borel-measurable function given enough width; what RASP constrains is the movement of information between positions, which only `select` and `aggregate` perform (Section 3.1).
