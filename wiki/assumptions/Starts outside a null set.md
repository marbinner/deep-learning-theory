---
type: assumption
aliases: [Almost every start]
summary: "The statement holds for all starting weights outside a set of Lebesgue measure zero, which may contain special starts such as zero or balanced weights."
axis: initialization
review: draft
---

The starting weights are fixed numbers. The statement holds for all of them outside an exceptional set of Lebesgue measure zero. So it holds with probability one for a random start whose law has a density, at every scale of the weights.

## Remarks

- **What it excludes.** The exceptional set can contain a start at zero, balanced starts and starts at a critical point of the loss, about which a statement of this kind says nothing.
- **Compare.** [[Training sets outside a null set]] is the same condition on the training set.
