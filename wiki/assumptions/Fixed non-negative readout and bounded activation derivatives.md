---
type: assumption
summary: "The second-layer weights and the biases of a two-layer network are fixed and bounded, the second-layer weights are non-negative, and the activation has bounded first and second derivatives."
axis: architecture
source: "[[montanari2026phase]]"
locator: "Section 1, Assumption 1(c) and (d)"
review: draft
---

The network has one hidden layer. Its second-layer weights and its biases do not change during training and are bounded by a constant, and the second-layer weights are non-negative. The activation is twice continuously differentiable with bounded first and second derivatives. The output is the average over the hidden units.

```quote
In order to focus on the feature-learning aspects of this problem and avoid inessential technicalities, we will only train the first-layer weights ${\bm{\Theta}}$ and and regard $(a_{j},b_{j})_{j=1}^{m}$ as fixed.
```

## Remarks

- Only the first layer is trained. The number of hidden units is unrelated to the number of directions of the target.
