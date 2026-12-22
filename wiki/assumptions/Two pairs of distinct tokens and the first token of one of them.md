---
type: assumption
summary: A sequence shows two pairs of distinct tokens and then the first token of one of the pairs, and the label is the token that stood after it.
axis: [data, target]
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Induction heads]]", "[[Training dynamics of attention]]"]
review: draft
---

There are five tokens. A sequence has five positions. The first four hold four different tokens, which form two pairs of neighbours, and the fifth holds the first token of one of the two pairs. The label is the second token of the same pair. All 240 sequences are equally likely.

## Remarks

- It is a small version of the recall task in [[Block-list prediction with interchangeable tokens]], with fixed positions, no rare tokens and no associations that could be memorized. Four tokens would be the fewest that allow two such pairs. With five, one token is always absent.
- The set of sequences does not change when the five tokens get other names. This is the symmetry that the experiments on this task use.
