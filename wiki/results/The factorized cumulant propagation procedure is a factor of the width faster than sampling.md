---
type: result
summary: Representing the cumulant tensor of the largest order in a factored form makes the cumulant-propagation estimate of a wide random network's expected output a factor of the width cheaper than sampling.
rigor: proved
kind: theorem
provenance: published
source: "[[wu2026estimating]]"
locator: "Theorem 5.2"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Gaussian initialization of a fully connected network]]", "[[Width and input dimension grow together]]"]
independent-of: [target, objective]
about: ["[[Neural network Gaussian process]]"]
review: draft
---

Take the setting of [[cumulant propagation matches sampling at estimating the expected output of a wide random MLP]]: a [[multilayer perceptron]] of depth $L$ with no biases, polynomial activation functions, the [[Gaussian initialization of a fully connected network]] with $\sigma_w^2 = 2$ and $\sigma_b^2 = 0$, every width equal to the input dimension ([[width and input dimension grow together]]), and a Gaussian input ([[isotropic Gaussian covariates]]). If in addition the target mean squared error satisfies $\tau = O(1/m^2)$, then the estimation procedure $\mathcal{G}$ of that result can be made to run in time $O(m/\tau)$ instead of $O(m^2/\tau)$, while returning the same estimate. The procedure is the factorized version of cumulant propagation: the cumulant tensor of the largest order $q$, for $q \ge 3$, is kept in a factored representation of size $m^{q-1}$ and stays in that form through every step, while the cumulants of lower order are left unfactored.

```quote
Theorem 5.2. In Theorem 5.1, if we also require that $\varepsilon\!\left(n\right)^{2}=O\!\left(\frac{1}{n^{2}}\right)$, then $\mathbb{G}\left(\boldsymbol{\theta},\varepsilon\right)$ can be made to run in time $O\!\left(\frac{n}{\varepsilon^{2}}\right)$.
```

## Proof

In the source, Theorem 5.2, from the factorized algorithm of Section 4.3 and Section S.4.3. A cumulant tensor of order $q \ge 3$ is symmetric and admits a representation of size $m^{q-1}$ that the linear step and the nonlinear step both preserve, so the same computation costs a factor of the width less, up to constant factors, which the source says scale quadratically rather than linearly with the depth.

## Remarks

- The extra hypothesis is a condition on the target error, not on the network: the estimate has to be accurate to order one over the squared width, which the source says is reached with a maximum cumulant order of at least two, at a cost comparable to sampling with of order $m$ samples (footnote 6 of Section 5).
- The factor of the width is in the number of floating-point operations. The source reports that measured in wall-clock time the advantage is smaller, and attributes the difference to its implementation (Appendix I).
- The factorized and unfactored versions are the same algorithm when the maximum cumulant order is two, which the source notes in the caption of Figure 2: only the largest cumulant tensor is factored, and it has order at least three.
