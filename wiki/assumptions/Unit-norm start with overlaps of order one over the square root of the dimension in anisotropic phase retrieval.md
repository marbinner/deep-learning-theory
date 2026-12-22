---
type: assumption
summary: "The weight vector starts on the unit sphere, and its overlap with the signal and the coefficient of its fastest growing mode are both of the order of one over the square root of the dimension."
axis: initialization
source: "[[braun2025fast]]"
locator: "Section 2 and Assumption A1, Appendix B"
uses: ["[[Phase retrieval (definition)]]"]
review: draft
---

The weight vector $\theta_0$ starts uniformly at random on the unit sphere. The proofs use two consequences as conditions. The overlap $\theta_0^\top \Sigma \theta^\star$ with the signal is of order $d^{-1/2}$. So is the coefficient of $\theta_0$ in the mode of the linearized dynamics that grows fastest.

```quote
The learner maintains a weight vector $w(t)\in\mathbb{R}^{d}$, initialized uniformly at random on the unit sphere $\mathbb{S}^{d-1}$. [...] The assumption in A1 is natural under random initialization.
```

## Remarks

- For a random start both quantities are of order $d^{-1/2}$ with large probability. The source does not derive the condition for every start, and states it as an assumption (Remark 6).
- [[Uniform initialization on the sphere]] is the same start for [[Spherical online SGD]], where the weight vector is also kept on the sphere during training. Here its norm is free.
