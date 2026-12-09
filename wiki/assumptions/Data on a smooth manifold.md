---
type: assumption
summary: Inputs drawn from one compact manifold, a Lipschitz target on it without noise, a learned model that is Lipschitz, and a Lipschitz loss that vanishes at the target.
source: "[[bahri2024explaining]]"
locator: "Section 2.2 and Theorems 2 and 3"
assumes: ["[[Inputs uniform on a compact manifold]]", "[[Noiseless Lipschitz target function]]", "[[Lipschitz learned model]]", "[[Lipschitz loss that vanishes at the target]]"]
review: draft
---

What the two bounds of the source on resolution-limited scaling share:

- the training and test inputs are [[inputs uniform on a compact manifold]];
- the labels come from a [[noiseless Lipschitz target function]];
- training returns a [[Lipschitz learned model]];
- the loss is a [[Lipschitz loss that vanishes at the target]].

## Remarks

- Together the four conditions turn the distance between a test point and the nearest point at which the model equals the target into a bound on the loss: over that distance neither the model nor the target can change by much.
- Where the model equals the target is not in the list, because the two bounds differ in it: at the training points for the bound in the dataset size ([[interpolation of the training data]]), and at as many sampled points as the model has parameters for the bound in the model size ([[agreement with the target at as many sampled points as parameters]]).
