---
type: assumption
summary: Every factor of a deep matrix factorization starts with the same non-zero singular values as its neighbours, so that the product matrix obeys a closed dynamical equation.
axis: initialization
source: "[[arora2019implicit]]"
locator: "Section 3, Eq. (5)"
models: ["[[Matrix factorization]]"]
review: draft
---

The factors $W^{(1)}, \dots, W^{(N)}$ of a [[Deep matrix factorization|deep matrix factorization]] are **balanced at initialization**:

$$W^{(l+1)}(0)^\top W^{(l+1)}(0) = W^{(l)}(0) W^{(l)}(0)^\top \qquad \text{for } l = 1, \dots, N-1 .$$

The condition holds exactly for identity initialization and approximately, with high probability, for layer-wise independent random initializations with a small enough standard deviation ([[arora2019implicit]], Section 3).

```quote
and in accordance with past work, assume that factors are balanced at initialization, i.e.: [...] Equation (5) is satisfied approximately in the common setting of near-zero initialization (it holds exactly in the “residual” setting of identity initialization — cf. [23, 5]).
```

## Remarks

- Balancedness is what makes the dynamics of the product matrix close: [[arora2019implicit]] and [[razin2020implicit]] build their analyses on it.
- [[razin2020implicit]] report experiments in which balanced and unbalanced random initializations behave alike once the learning rate and the initialization are small (Figure 1), and give a partial theory for the unbalanced case in their Appendix A.
- The condition is the matrix-factorization case of [[Approximate balancedness]] at zero tolerance.