---
type: assumption
summary: The number of in-context examples in the prompt goes to infinity, with the model, the concept family and the length of each example fixed.
axis: regime
source: "[[xie2022explanation]]"
locator: "Theorem 1"
review: draft
---

The number of training examples $n$ of the prompt goes to infinity, with the pretraining distribution, the family of concepts and the length of each example fixed. Every statement under this condition describes the limit of the prediction as the examples accumulate; it says nothing about a finite number of examples.

```quote
Assume the assumptions in Section 2.1 hold. If Condition 1 holds, then as $n\rightarrow\infty$ the prediction according to the pretraining distribution is [...]
```

## Remarks

- The condition is the asymptotic regime of [[In-context learning is implicit Bayesian inference over latent concepts]]: the source proves convergence as $n \to \infty$ and gives no rate in $n$.
- The condition is the one part of the setup that every result of [[xie2022explanation]] assumes: the convergence in Theorem 1, the excess-risk bounds in Theorems 2 and 3, and the statement that the error decreases with the example length all take $n \to \infty$.
