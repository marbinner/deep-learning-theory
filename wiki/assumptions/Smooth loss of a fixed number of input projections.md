---
type: assumption
aliases: [Projective model]
summary: "The loss on one example depends on the input only through its projections on a fixed number of weight vectors, with three derivatives of polynomial growth."
axis: [architecture, objective]
source: "[[gheissari2025universality]]"
locator: "Definition 1.1, Assumption 1"
review: draft
---

The parameters are a fixed number of weight vectors in $\mathbb{R}^d$ and a fixed number of further scalars, such as the weights of a second layer. The loss on one example is a function of the projections of the input on the weight vectors, of the scalars and of the class of the example, plus an $\ell_2$ penalty on the weight vectors. The first derivatives of this function have three further continuous derivatives of polynomial growth in the projections, with constants that are uniform while the scalars stay bounded. Teacher vectors may be among the weight vectors and are then held fixed.

```quote
A statistical model $(L,\mathcal{P}_{X})$ is called a projective model if $L(\Theta,X)$ is a function $\psi$ of the inner products
[...]
In words, this is the set of thrice continuously-differentiable functions whose partial derivatives up to order three are all of polynomial growth of order $q$ with uniform bound on the constants.
```

## Remarks

- Multiclass logistic regression, two-layer networks of fixed width with a smooth activation, and single-index and multi-index models with the squared loss are the source's examples (Section 1.3). The ReLU is not smooth enough.
- [[jagannath2026highdimensional]] asks for slightly less: the function itself has three continuous derivatives of polynomial growth (Assumption 9.1 there).
