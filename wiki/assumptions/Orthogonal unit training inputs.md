---
type: assumption
summary: The training inputs are unit vectors and every pair of them is orthogonal.
axis: data
source: "[[shan2021theory]]"
locator: "Appendix D.2"
review: draft
---

The training inputs $x_1, \dots, x_n$ are unit vectors, $\lVert x_i \rVert = 1$, and every two of them are orthogonal, $x_i^\top x_j = 0$ for $i \ne j$.

```quote
We assume $\{\bm{x^{\mu}}\}$ to be all unit vectors that are pairwise perpendicular and $y^{\mu}\in\{-1,1\}$.
```

## Remarks

- Section 6.1 draws the inputs i.i.d. from the unit sphere, which does not make them pairwise perpendicular; the orthogonality is stated at the start of Appendix D.2, where the derivation uses it.
- The source uses this structure so that the sum over training examples in the derivation reduces to one term, and says that the case of a finite but small variance around the centres of a Gaussian mixture is treated in Appendix D.3.
- The source's experiments use Gaussian inputs rather than exactly orthogonal ones, so the condition is the one the derivation assumes and not the one the simulation draws.
