---
type: definition
kind: property
summary: Resolution-limited scaling is the regime in which one of data or model size is effectively infinite and the loss falls as a power law whose exponent is set by the data, typically below one.
source: "[[bahri2024explaining]]"
locator: "Sections 1.2 and 2.2"
review: draft
---

**Resolution-limited scaling** is the regime in which one of the dataset size or the model size is effectively infinite, and the loss falls as a [[Power-law scaling of the test loss|power law]] in the other,

$$R(\nu) \asymp \nu^{-\alpha},$$

with an exponent that depends on the data and on the model rather than being fixed at one; empirically it is typically between zero and one. The name refers to the picture behind it: more data or more parameters let the model resolve the data manifold into smaller pieces, and the loss falls with the linear size of a piece.

## Remarks

- The exponent is typically below one, which separates the regime from [[Variance-limited scaling]]; the two regimes meet where the two sizes become comparable, and the power law holds only while the hierarchy between them is maintained ([[bahri2024explaining]], Section 4.1).
- In the picture of [[bahri2024explaining]], the exponent is set by the dimension of the data manifold: for a model that interpolates data on a $d$-dimensional manifold the loss is bounded by $O(n^{-1/d})$ in the dataset size and by $O(m^{-1/d})$ in the number of parameters.
- The regime is where the exponent is *not* universal: it changes when the input distribution changes and not when the target task changes within one dataset ([[bahri2024explaining]], Section 3.3).
