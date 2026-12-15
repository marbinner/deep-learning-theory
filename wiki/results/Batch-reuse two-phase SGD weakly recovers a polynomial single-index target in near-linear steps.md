---
type: result
summary: Batch-reuse two-phase SGD leaves a positive fraction of first-layer units with overlap at least inverse polylogarithmic in the dimension after O(d polylog d) steps for a polynomial single-index target.
rigor: proved
kind: theorem
provenance: published
source: "[[lee2024neural]]"
locator: "Theorem 1"
assumes: ["[[Single-index models (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Noiseless labels]]", "[[Polynomial single-index link]]", "[[Dimension tending to infinity]]", "[[Two-layer network (definition)]]", "[[Small random-sign readout with spherical first layer]]", "[[Polynomial activation with positive Hermite moments]]", "[[Batch-reuse two-phase SGD]]", "[[Squared loss]]"]
models: ["[[Single-index models]]", "[[Two-layer network]]"]
about: ["[[Data reuse in multi-index learning]]"]
review: draft
---

Let the inputs be standard Gaussian in $\mathbb{R}^d$ and let the labels be a noiseless single-index target whose link is a polynomial of one variable. Train a two-layer network by the batch-reuse two-phase SGD procedure on the squared loss, with first-layer weights uniform on the unit sphere, small random-sign output weights, and a polynomial activation whose derivative products have positive Hermite moments at Hermite degrees $0$ and $1$.

For suitable step sizes and interpolation parameters, there is a constant depending only on the target degree such that after Phase I is run for a number of steps of order $d$ times a polylogarithmic factor, with probability tending to one as $d$ grows, a subset of the units whose size is of order the width up to polylogarithmic factors has first-layer weights with inner product along the target direction at least a constant divided by a polylogarithmic factor in $d$.

```quote
Under Assumptions 1 and 2, for suitable choices of hyperparameters $\eta^{t}=\tilde{O}_{d}(Nd^{-1})$ and $1-\xi^{t}=o_{d}(1)$, there exists constant $C(q)$ such that after Phase I of Algorithm 1 is run for $2T_{1,1}=C(q)\cdot d\mathrm{polylog}(d)$ steps, with high probability, there exists a subset of neurons $\boldsymbol{w}_{j}^{2T_{1}}\in\mathcal{W}$ with $|\mathcal{W}|=\tilde{\Theta}(N)$ such that $\big|\langle\boldsymbol{w}_{j}^{2T_{1}},\boldsymbol{\theta}\rangle\big|>c$ for some $c\gtrsim 1/\mathrm{polylog}(d)$.
```

## Proof

The source proves Theorem 1 in Appendix B by tracking the evolution of each neuron during Phase I. The two consecutive gradient steps on the same example produce a non-correlational term: the interpolation step projects the first update onto the sphere, and the second update correlates the weight with a non-linear function of the label. With an activation whose derivative products have positive Hermite coefficients, the population update moves the overlap away from zero; the finite-sample fluctuation is controlled over $O(d)$ steps by Gaussian concentration.

## Remarks

- The overlap is only weak recovery: it is at least a constant divided by a polylogarithmic factor, not a constant independent of the dimension. The source says random initialization gives overlap of order $d^{-1/2}$, so this escapes the initial scale.
- The number of Phase-I steps equals the number of fresh samples, because one fresh example is drawn every two steps. Each sample is used in two consecutive gradient evaluations, which is the data reuse the theorem analyses.
- The source writes the data model with additive label noise; this note states the noiseless special case where that noise is zero.
- The result is stated for a polynomial link and polynomial activation satisfying Assumption 2 of the source. The choice of hyperparameters is $\eta^t = \tilde{O}_d(m d^{-1})$ and $1-\xi^t = o_d(1)$; the source writes the width as `N`, the target direction as `\theta`, and the target degree as `q`. This note uses the wiki's width $m$ and keeps the source notation in the quotation.
