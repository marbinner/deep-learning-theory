---
type: result
summary: With noiseless labels from a target in the Gaussian-kernel RKHS on a compact cube, every interpolating function in the space is uniformly close to the target, with an error falling exponentially in the d-th root of n over log n.
rigor: proved
kind: theorem
provenance: published
source: "[[belkin2019reconciling]]"
locator: "Appendix A, Theorem 1"
assumes: ["[[Inputs uniform on a compact cube]]", "[[Noiseless labels]]", "[[Target in the Gaussian-kernel RKHS]]", "[[Gaussian-kernel RKHS]]", "[[Interpolation of the training data]]"]
independent-of: [initialization, objective, algorithm, regime]
about: ["[[Double descent]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

Let $f^\star$ be a function in the [[Gaussian-kernel RKHS|Gaussian-kernel RKHS]] $\mathcal{H}$ of the Gaussian kernel, and let $(x_i, y_i)$, $i = 1, \dots, n$, be independent draws with $x_i$ uniform on a compact cube $\mathcal{X} \subset \mathbb{R}^d$ and $y_i = f^\star(x_i)$. Then there are absolute constants $\Gamma, \Pi > 0$ such that every $f \in \mathcal{H}$ that interpolates the data, $f(x_i) = y_i$ for all $i$, satisfies, with high probability,

$$\sup_{x \in \mathcal{X}} \left\lvert f(x) - f^\star(x) \right\rvert < \Gamma \exp\left(-\Pi (n/\log n)^{1/d}\right) \left( \lVert f^\star \rVert_{\mathcal{H}} + \lVert f \rVert_{\mathcal{H}} \right).$$

The bound holds for every interpolating function in the space, whatever produced it. Its right-hand side is smallest for the interpolant of smallest norm, and the minimum-norm interpolant has norm no larger than that of the target.

```quote
Suppose the training data $(x_{1},y_{1}),\dotsc,(x_{n},y_{n})$ are sampled independently by drawing $x_{i}$ uniformly from a compact domain in ${\mathbb{R}}^{d}$, and assigning the label $y_{i}=h^{*}(x_{i})$ using a target function $h^{*}\in{\mathcal{H_{\infty}}}$. [...] There exists absolute constants $A,B>0$ such that, for any interpolating $h\in{\mathcal{H_{\infty}}}$ (i.e., $h(x_{i})=y_{i}$ for all $i$), so that with high probability

$$\sup_{x\in\Omega}|h(x)-h^{*}(x)|<Ae^{-B(n/\log n)^{1/d}}\left(\|h^{*}\|_{\mathcal{H_{\infty}}}+\|h\|_{\mathcal{H_{\infty}}}\right).$$
```

> [!notation]
> - $\Gamma$ — an absolute constant in the bound.
> - $\Pi$ — an absolute constant in the exponent.

## Proof

In the source, Appendix A, as a proof sketch. The fill of the sample, the largest distance from a point of the cube to the nearest training input, is $O((n/\log n)^{-1/d})$ with high probability, by a grid partition of the cube and the union bound. Applying Theorem 11.22 of Wendland's *Scattered Data Approximation* to the difference $f - f^\star$, which vanishes on the training inputs, gives the bound.

## Remarks

- The source writes `h^{*}` for the target, `h` for the interpolating function and `\mathcal{H_{\infty}}` for the Gaussian-kernel RKHS; this note translates them to $f^\star$, $f$ and $\mathcal{H}$, and writes `A` and `B` as $\Gamma$ and $\Pi$.
- The bound is for noiseless labels. The source says so and notes that there is empirical evidence that minimum-norm interpolating solutions generalize well even under large label noise, which the bound does not cover.
- The exponent $(n/\log n)^{1/d}$ carries the dimension of the input space: the bound weakens as $d$ grows, which is the content of the fill estimate.
- The source reads the bound as a justification for the small-norm inductive bias: among the interpolating functions it is the one of smallest norm whose distance to the target the bound controls. This is the mechanism the paper posits for the second descent of [[Double descent]].
