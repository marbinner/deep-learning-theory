---
type: assumption
aliases: [Almost every training set]
summary: "The statement holds for all training inputs and targets outside a set of Lebesgue measure zero, which may contain special cases of interest."
axis: [data, target]
review: draft
---

The training inputs and the targets are fixed arrays of real numbers. The statement holds for all of them outside an exceptional set of Lebesgue measure zero. So it holds with probability one if they are drawn from a law with a density.

## Remarks

- **What it excludes.** The exceptional set can contain the cases that theory likes best: whitened inputs, a target of low rank, a target that is zero. A statement of this kind says nothing about them, and the opposite is often true there.
- **What it does not say.** Near an exceptional case the statement still holds, but the quantities in it can be close to those of the exceptional case. A count that is right for almost every training set can be of little use in practice if some of the numbers that it counts hardly matter.
