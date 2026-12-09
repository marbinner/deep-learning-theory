---
type: assumption
summary: The factors of a deep matrix factorization are initialized randomly with a standard deviation that goes to zero, and trained by gradient flow.
axis: initialization
source: "[[razin2020implicit]]"
locator: "Section 4.2 and Proposition 3"
models: ["[[Matrix factorization]]"]
review: draft
---

The factors $W^{(1)}, \dots, W^{(L)}$ of a [[deep matrix factorization]] are initialized independently at random with a small standard deviation, and the product matrix is trained by [[gradient flow (definition)|gradient flow]], the limit of gradient descent as the learning rate goes to zero. The results are stated as the standard deviation and the learning rate go to zero, and as the loss tends to zero.

```quote
As a theoretical surrogate for gradient descent with small learning rate and near-zero initialization, similarly to [34] and [8] (as well as other works analyzing linear neural networks, e.g. [75, 6, 53, 7]), we study gradient flow (gradient descent with infinitesimally small learning rate)
```

## Remarks

- This is the regime in which [[razin2020implicit]] prove their Theorem 1 and in which [[arora2019implicit]] report their experiments: small step size and near-zero initialization.
- The source reports that balanced and unbalanced random initializations behave alike once the learning rate and the initialization are small (Figure 1 of [[razin2020implicit]]).
- It is a condition on both the initialization and the algorithm; the two go together because the small-initiability results are statements about the flow, not about a fixed-step method.
