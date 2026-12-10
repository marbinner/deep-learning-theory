---
type: result
summary: Layerwise projected online SGD moves the first-layer weights of a two-layer network onto the support of a nested monomial target in a number of steps set by the largest leap.
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2023leap]]"
locator: "Theorem 2"
models: ["[[Two-layer network]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Low-degree polynomial target on a low-dimensional subspace]]", "[[Target on a coordinate subspace]]", "[[Bounded number of latent coordinates as the dimension grows]]", "[[Smooth activation with non-vanishing Hermite coefficients]]", "[[Layerwise projected online SGD]]", "[[Squared loss]]", "[[Random sign initialization of the two-layer network]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be standard Gaussian and the labels be the value of the target at the input plus independent sub-Gaussian noise; let the target be a polynomial $f^\star(x) = g(u)$ in $r$ of the input coordinates, where $u$ is the vector of those coordinates and $g$ is a **nested sum of monomials**: its $\ell$-th monomial, for $\ell = 1, \dots, s$, is a product of Hermite polynomials in the coordinates $1$ to $r_\ell$, and the degrees of the coordinates $r_{\ell-1}+1$ to $r_\ell$ that it adds to the earlier ones add to $D_\ell \ge 2$, with $0 = r_0 < r_1 < \dots < r_s = r$. Let $D = \max_\ell D_\ell$ be the largest leap. Train a two-layer network of width $m$ by [[Layerwise projected online SGD]] with the step count and learning rate of Theorem 1, in which $D$ plays the role of the degree. Then for any constant $c_1 > 0$, with probability at least $1 - m d^{-c_1}$ and with the other constants depending on $c_1$, $D$ and the activation, for every neuron that satisfies the source's sign condition at initialization:

- every coordinate in the support is within a constant over $\sqrt{d \log d}$ of $\pm\Delta$, with the sign it had at initialization;
- every coordinate outside the support has moved by at most a constant times $\delta^2/\sqrt{d}$, and the squared norm of the coordinates outside the support is $1$.

```quote
Let $h_{*}:\mathbb{R}^{P}\to\mathbb{R}$ be defined as in Eq. (11) and assume $\sigma$ satisfy Assumption 1. Then with the same choice of hyperparameters as in Theorem 1, with $D$ now corresponding to the biggest leap, we have with probability at least $1-Md^{-C_{*}}$: for any neuron $j\in[M]$ that satisfies $a^{0}\mu_{\overline{D}_{j}}(\sigma)(w_{j,1}^{0})^{k_{1}}\cdots(w_{j,P_{l}}^{0})^{k_{P_{l}}}>0$ for all $l\in[L]$, [...] On the support: $\big|w_{j,i}^{\overline{T}_{1}}-\text{sign}(w_{j,i}^{0})\cdot\Delta\big|\leq C_{5}/\sqrt{d\log(d)}$ for $i=1,\ldots,P$. [...] Outside the support: $|w_{j,i}^{\overline{T}_{1}}-w_{j,i}^{0}|\leq C_{6}r^{2}/\sqrt{d}$ for $i=P+1,\ldots,d$ and $\sum_{i>P}(w_{j,i}^{\overline{T}_{1}})^{2}=1$.
```

> [!notation]
> - $s$ — the number of monomials of the nested sum.
> - $u$ — the vector of the $r$ relevant coordinates of an input.
> - $c_1$ — a constant in the probability bound, depending only on the largest leap and the activation.

## Proof

The source proves the theorem in Appendix D. The proof decomposes each first-layer weight's trajectory into a drift and a martingale term, as in the information-exponent analysis, and shows that after the coordinates up to $r_{\ell-1}$ are aligned it takes of order $d^{(D_\ell + D)/2 - 1}$ steps, up to logarithmic factors, to align the coordinates up to $r_\ell$. The step count of Theorem 1 is set by the largest leap $D$. The constants in the two conclusions depend only on $D$, the activation and the constants of the algorithm.

## Remarks

- The theorem is about the first phase alone: it says the first-layer weights reach the support, not that the network fits the target. Fitting the second layer is a separate step, which [[Layerwise online SGD learns a multilinear leap-staircase target in the time set by its largest leap|the corollary for multilinear targets]] states together with the step count of the second phase.
- The sign condition at initialization is what makes the drift push a coordinate towards the sign it already has; a neuron whose output weight and initial first-layer weights have the opposite signs is not aligned by the source's argument, and the source allows the event to fail for it with probability of the order of $m d^{-c_1}$.
- The source assumes [[Target on a coordinate subspace]]: the relevant coordinates are a subset of the input coordinates, because the entrywise projection is not rotationally equivariant (Section 3).
- The source writes the target as `h_*`, the numbers of coordinates as `P_1, ..., P_L`, the total degree of the $\ell$-th monomial as `D_l`, and the largest leap as `D`; this note uses the wiki's $f^\star$ and $g$, writes the coordinate cutoffs as $r_\ell$, and keeps $D$ for the largest leap.

