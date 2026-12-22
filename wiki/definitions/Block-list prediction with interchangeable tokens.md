---
type: definition
kind: object
axis: [data, target]
summary: Predict the next token from a list of short blocks of tokens, where paired common tokens are interchangeable, rare tokens get new embeddings in every sequence, and every block sits at a random offset.
source: "[[musat2026invariant]]"
locator: "Sections 2.1 and 2.2, Assumptions 1 to 3 in Appendix A.1"
review: draft
---

A sequence is a list of blocks of at most $k$ tokens each, and the target is the token that follows the last block. In-context recall is the case of pairs: the sequence shows pairs of an item and its label and ends with one of the items, and the target is the label that stood after it. The data have three symmetries.

- **Common tokens are interchangeable.** The common tokens are split into disjoint pairs, the associations, and the only correlations between common tokens are those within a pair. Any relabelling of the common tokens that maps pairs to pairs leaves the distribution of the data unchanged.
- **Rare tokens are new every time.** The embeddings of the rare tokens are drawn again for every sequence, with the mean and second moment of the common ones, so nothing about them can be memorized.
- **Blocks float.** Every block has its own random position offset, uniform and independent of the others, as if irrelevant text separated the blocks.

```quote
In inductive reasoning tasks, predictions typically depend on high-level structure, rather than on arbitrary choices of tokens or absolute positions. We now describe a few symmetries present in our data, which may impose such structure.
```


## Remarks

- Because blocks float, positions carry information only within a block: a token can be asked for its predecessor, but not for its distance to another block.
- The class contains recall over several hops, in-context prediction of longer patterns, and other tasks in which the answer is found by matching against the context (Section 2.1).
- The source treats pairings that are not symmetric in its Appendix B.
