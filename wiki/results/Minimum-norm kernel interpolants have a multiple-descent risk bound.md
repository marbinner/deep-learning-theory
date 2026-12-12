---
type: result
summary: For minimum-norm kernel interpolants with sub-Gaussian independent coordinates, the risk upper bound has a multiple-descent shape as the input dimension grows as a power of the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[liang2020multiple]]"
locator: "Theorem 1 (informal), with Theorems 2 and 3"
assumes: ["[[Conditional noise bound on the label]]", "[[Dimension grows as a power of the sample size]]", "[[Inner-product kernel with positive Taylor coefficients]]", "[[Minimum-norm kernel interpolant]]", "[[Positive Taylor coefficients up to the required order]]", "[[Squared loss]]", "[[Sub-Gaussian independent coordinates]]", "[[Target in a reproducing kernel Hilbert space with a square-integrable representer]]"]
independent-of: [initialization]
about: ["[[Multiple descent]]"]
quantity: ["[[Population risk]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

Consider the [[minimum-norm kernel interpolant]] in the reproducing kernel Hilbert space of an [[Inner-product kernel with positive Taylor coefficients|inner-product kernel with positive Taylor coefficients]] $K(x,z) = h(x^\top z/d)$. Let the inputs have [[Sub-Gaussian independent coordinates|independent sub-Gaussian coordinates]], let the labels satisfy the [[Conditional noise bound on the label|conditional noise bound]], and let the target satisfy the [[Target in a reproducing kernel Hilbert space with a square-integrable representer|representer condition]]. Let the input dimension grow as a power of the sample size, $d = n^\kappa$ with $\kappa \in (0,1)$, and let $n$ be large enough that $d^\iota \log d \lesssim n \lesssim d^{\iota+1}$ for an integer $\iota \ge 1$, with the kernel's Taylor coefficients satisfying [[Positive Taylor coefficients up to the required order|the positivity condition]] for that $\iota$. Then, with probability at least $1 - \varsigma - \exp(-\Omega(n/d^\iota))$ for every $\varsigma > 0$ over the design, the expected squared distance from the interpolant to the target is at most

$$C\left(\frac{d^\iota}{n} + \frac{n}{d^{\iota+1}}\right),$$

where $C$ does not depend on $d$ or $n$. The exponent of this bound, as a function of $\kappa$, is $\varrho = \min\{(\iota+1)\kappa - 1, 1 - \iota\kappa\}$; the bound has a valley at each $\kappa = 1/(\iota+1/2)$, where $\varrho$ is largest, so the bound has a multiple-descent shape as $\kappa$ varies.

```quote
The present paper aims to paint a more comprehensive picture, studying the performance of the minimum-norm interpolants in a general scaling regime $d\asymp n^{\alpha}$, $\alpha\in(0,1)$. [...] We make two observations. First, for any integer $\iota\geq 1$, for $\alpha\in[\frac{1}{\iota+1},\frac{1}{\iota})$, there exists a “valley” on the curve at each $d=n^{\frac{1}{\iota+1/2}}$ where the rate is fast (of the order $n^{-\beta}$ with $\beta=\frac{1}{2\iota+1}$). [...] For any integer $\iota\geq 1$, consider $d=n^{\alpha}$ where $\alpha\in[\frac{1}{\iota+1},\frac{1}{\iota}).$ Consider a general function $h\in C^{\infty}(\mathbb{R})$ and define the inner product kernel $k(x,z)=h(x^{\top}z/d)$. Consider $n$ $i.i.d.$ data pairs $(x_{i},y_{i})$ drawn from $\mathcal{P}_{X,Y}$, and denote the target function $f_{*}(x)=\mathbb{E}[Y|X=x]$. Suppose the conditions on $f_{*},h$ and $\mathcal{P}_{X,Y}$ specified by Theorems 2-3 are satisfied. With probability at least $1-\delta-e^{-n/d^{\iota}}$ on the design $\bm{X}\in\mathbb{R}^{n\times d}$, [...] $\beta:=\min\left\{(\iota+1)\alpha-1,1-\iota\alpha\right\}\geq 0.$ Here the constant $C(\delta,h,\iota,\mathcal{P})$ does not depend on $d,n$, with $\mathcal{P}$ denoting the distribution of each coordinate of $X$.
```

> [!notation]
> - $\varrho$ — the exponent of the risk bound as a function of $\kappa$; the source writes it `\beta`.
> - $C$ — a constant that does not depend on $d$ or $n$.
> - $\varsigma$ — an arbitrary positive failure probability.

## Proof

In the source, the bound is the sum of a variance bound (Theorem 2) and a bias bound (Theorem 3), both obtained from the restricted lower isometry of the empirical kernel matrix on a filtration of polynomial feature spaces (Proposition 1). The variance is controlled by the smallest eigenvalue of the empirical covariance on each space, and the bias is bounded by a multiple of the variance term.

## Remarks

- The result is an upper bound on the risk, not a lower bound. The source states that proving a lower bound with the multiple-descent behaviour remains open, so the bound does not establish that the risk itself has several peaks.
- The source writes the risk exponent as `\beta`; this note writes $\varrho$, because the wiki uses that letter for the coefficient vector of a linear model.
- The bound is on the expected squared distance to the target, which is the [[population risk]] with the squared loss minus the variance of the labels. The source writes the kernel as `k`, the input distribution as `\mathcal{P}_X` and the target as `f_*`; this note writes $K$, $\mathcal{D}$ and $f^\star$.
- The simulations in the source's Figure 2 show several peaks in the variance of the interpolant at the locations the theory predicts, for one sample size; they are evidence for the shape of the bound, not a proof of a lower bound.
