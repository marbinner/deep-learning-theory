---
type: assumption
summary: "The initial macroscopic state of the linear VAE converges to a deterministic matrix and the initial microscopic parameters have bounded fourth moments."
axis: initialization
source: "[[ichikawa2023learning]]"
locator: "Section 4, assumptions (A.3)-(A.4)"
review: draft
---

At initialization, the macroscopic state of the parameters converges to a deterministic matrix as the input dimension grows, and the decoder, encoder, variance and feature-matrix entries have fourth moments bounded uniformly in the input dimension; the initial encoder covariance is nonzero.

```quote
The initial macroscopic state $\mathcal{M}^{0}$ satisfies ${\mathbb{E}}\|{\mathcal{M}}^{0}-\bar{{\mathcal{M}}}^{0}\|_{F}\leq C/\sqrt{N}$, where $\bar{{\mathcal{M}}}^{0}$ is a deterministic matrix and $C$ is a constant independent of $N$. [...] For $i=1,2,\ldots,N$, the initial microscopic state $X^{0}=[W^{0},V^{0},D^{0}]$ satisfies ${\mathbb{E}}[\sum_{m=1}^{M}\{(W_{im}^{0})^{4}+(V_{im}^{0})^{4}+(D_{m}^{0})^{4}\}+\sum_{m=1}^{M^{\ast}}(W_{im}^{\ast})^{4}]\leq C$, where $C$ is a constant independent of $N$ and $D^{0}\neq{\bm{0}}_{M\times M}$.
```

## Remarks

The source explains that (A.3) ensures the initial macroscopic state converges as the input dimension goes to infinity, and (A.4) requires the feature matrix and initial microscopic state to have entries of order one (Section 4).
