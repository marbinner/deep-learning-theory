---
type: result
aliases: ["A ReLU network of fixed width and bounded split spectral norm product approximates a Holder target at the rate of depth to the minus smoothness over the dimension"]
summary: For a Hölder target on the unit cube and every approximation parameter D, a ReLU network of fixed width and fixed split spectral norm product approximates it with uniform error of order D to the minus smoothness over the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[shi2026optimal]]"
locator: "Theorem 4.1"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[Rectified linear activation]]", "[[The weights satisfy a split spectral norm product bound]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: ["[[Approximation error (definition)]]", "[[Split spectral norm product]]"]
quantity: ["[[Approximation error (definition)]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target $f^\star$ lie in the Hölder ball of smoothness $s > d/2 + 1$ and radius $B_0$ on the unit cube, as in [[Target in a Holder ball on the unit cube]], and let $D$ be any positive integer. Then there is a [[Rectified linear activation|ReLU]] network whose [[Split spectral norm product]] is at most a budget depending only on $d$, $s$ and $B_0$ (the source's class is written with a calligraphic budget of the order of $\max\{1, B_0\}$ times a constant depending only on $d$ and $s$), whose width is a bound depending only on $d$ and $s$, and whose depth grows with $D$ as $D\log(2D)$ — the source's explicit depth is $\lceil C_{d,s} D \log_2(2D) \rceil$ — with uniform error at most

$$C_{d,s}\, B_0\, D^{-s/d}.$$

The width and the norm product do not grow with the accuracy parameter $D$: only the depth does. The budget on the product is $\max\{1, B_0\}$ times a constant of $d$ and $s$ only, so it is fixed in $D$ but grows with the radius of the Hölder ball the target lies in.

```quote
Let $f\in\mathcal{H}^{s}([0,1]^{d},B_{0})$ with $s>d/2+1$ and $B_{0}\geq 0$. There exist constants $C_{d,s}\geq 1$, $W_{d,s}^{\mathrm{app}}\in\mathbb{N}^{+}$, and $G_{d,s}^{\mathrm{app}}\geq 1$ such that the following holds. For any $D\in\mathbb{N}^{+}$, there exists a ReLU network $\Phi_{D}\in\mathcal{F}_{\text{SSNN}}\big(L_{D},W_{d,s}^{\mathrm{app}},\max\{1,B_{0}\}G_{d,s}^{\mathrm{app}}\big)$ with $L_{D}=\lceil C_{d,s}D\log_{2}(2D)\rceil$ satisfying $$\big\|f-\Phi_{D}\big\|_{\infty}\leq C_{d,s}B_{0}D^{-s/d}.$$
```

> [!notation]
> - $B_0$ — the radius of the Hölder ball the target lies in, as in [[Target in a Holder ball on the unit cube]]; the source writes it with the letter B and a subscript.
> - $s$ — the smoothness index of the target, above $d/2 + 1$; the source writes it with the letter s.
> - $D$ — the approximation parameter: the depth of the constructed network grows with $D$; the source writes it with the capital letter D.
> - $C_{d,s}$ — a constant depending only on $d$ and $s$, at least one; the source writes it with two subscripts naming its dependencies.

## Proof

The source's Section 4.1: a grid-based Taylor quasi-interpolant approximates the target on a grid whose spacing is tied to $D$, and the quasi-interpolant is written as a ReLU network in the split-spectral-norm-constrained class, with the width and the norm product fixed and the depth carrying the accuracy.

## Remarks

- The norm product held fixed is the [[Split spectral norm product]], which bounds the Lipschitz constant of the network: the construction keeps the sensitivity of the network bounded while the depth grows, which is what the page's question asks about.
- The target class is one Hölder ball on the unit cube, not a composition class; the connection to compositional targets runs through [[A near-empirical-risk-minimum deep ReLU estimator attains the compositional rate]], which is a different, unconstrained setting.
- No matching lower bound on the width or the norm product is proved: the theorem shows the rate is attainable under a fixed product, not that a smaller product forces a slower rate.