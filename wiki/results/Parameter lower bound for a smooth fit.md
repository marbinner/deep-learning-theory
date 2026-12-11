---
type: result
summary: A class of p parameters that fits n samples in dimension d below the noise level must have Lipschitz constant at least of order the square root of n d over p.
rigor: proved
kind: theorem
provenance: published
source: "[[bubeck2023universal]]"
locator: "Theorem 4, Eqs. (2.12) and (2.14)"
assumes: ["[[Isoperimetric covariate distribution]]", "[[Labels in the interval from minus one to one]]", "[[Positive noise level]]", "[[Lipschitz parametrization by bounded parameters]]", "[[Training error below the noise level]]", "[[Dimension large compared with the Lipschitz bound]]", "[[Squared loss]]"]
independent-of: [initialization]
quantity: ["[[Lipschitz constant]]"]
about: ["[[Law of robustness]]"]
review: draft
---

Let the inputs be drawn from a distribution that is a mixture of $k$ distributions, each satisfying $c$-isoperimetry ([[isoperimetric covariate distribution]]), and let the labels lie in $[-1,1]$ with a [[positive noise level]] $\sigma^2 > 0$; the fit is measured by the [[squared loss]]. Let the function class be [[lipschitz parametrization by bounded parameters|smoothly parametrized]] by $p$ parameters, with diameter bound $M$ and parametrization constant $J$. Fix $\delta \in (0,1)$ and $\varepsilon > 0$, and suppose that the number of components satisfies $10^4 k \log(8k/\delta) \le n\varepsilon^2$.

Fix a Lipschitz bound $\Lambda > 0$ and suppose that the dimension satisfies the bound of [[dimension large compared with the Lipschitz bound]] for $\Lambda$. Then, with probability at least $1-\delta$ over the sample, no function in the class both [[training error below the noise level|fits the sample below the noise level]] with tolerance $\varepsilon$ and has $\mathrm{Lip}(f) \le \Lambda$: every such $f$ satisfies

$$\mathrm{Lip}(f) > \Lambda .$$

Taking $\Lambda$ equal to the right-hand side below, the conclusion reads: every such $f$ satisfies

$$\mathrm{Lip}(f) \ge \frac{\varepsilon}{\sigma\sqrt{C_2 c}}\sqrt{\frac{nd}{p\log\left(1 + 60MJ/\varepsilon\right) + \log(4/\delta)}} ,$$

where $C_2$ is an absolute constant. The bound decreases as the number of parameters grows, so the smaller the Lipschitz constant a model is required to have, the more parameters it needs.

> [!notation]
> - $C_2$ — an absolute constant, the one in the bound of the source.
> - $\delta$ — the failure probability: the statement holds with probability at least $1-\delta$.
> - $z_i$ — the noise part of label $i$: $z_i = y_i - \mathbb{E}[y \mid x_i]$.

```quote
The distribution $\mu$ of the covariates $x_{i}$ can be written as $\mu=\sum_{\ell=1}^{k}\alpha_{\ell}\mu_{\ell}$, where each $\mu_{\ell}$ satisfies $c$-isoperimetry [...] The expected conditional variance of the output is strictly positive, denoted $\sigma^{2}\equiv\mathbb{E}^{\mu}[Var[y|x]]>0$. [...] Then, with probability at least $1-\delta$ with respect to the sampling of the data, one has simultaneously for all $f\in\mathcal{F}$:

$$\frac{1}{n}\sum_{i=1}^{n}(f(x_{i})-y_{i})^{2}\leq\sigma^{2}-\epsilon\,\,\Rightarrow\,\,\mathrm{Lip}(f)\geq\frac{\epsilon}{\sigma\sqrt{C_{2}c}}\times\sqrt{\frac{nd}{p\log(1+60WJ\epsilon^{-1})+\log(4/\delta)}}\,.$$
```

## Proof

In the source, Theorem 4, from its Theorem 3. The proof discretizes the set of parameters of Lipschitz constant at most $\Lambda$ with a net of size at most $(1+60MJ/\varepsilon)^p$ and applies the finite-class bound to the net. That bound is the union bound over the net of a subgaussian tail: under isoperimetry the average of $f(x_i) z_i$ over the sample, with $z_i$ the noise part of the label, concentrates at a rate exponential in $\varepsilon^2 n d/(c \Lambda^2 \sigma^2)$, and a function that fits below the noise level must correlate with that noise. The factor $d$ in the exponent is what makes a smooth fit expensive.

## Remarks

- The theorem is stated for the squared loss. The source's Section 4 extends it to any bounded loss that is one-Lipschitz in the prediction, through a data-dependent Rademacher complexity that is at most of order $\mathrm{Lip}(f)\sqrt{c\log\lvert\mathcal{F}\rvert/(nd)}$; that is its Corollary 4.2, which is not a statement of this page.
- The dimension condition can be dropped at the cost of a factor $\sigma$ in the bound, by using the source's Theorem 2 in place of its Theorem 3, as the source notes after Theorem 4.
- The bound is on the worst-case Lipschitz constant, not on an average sensitivity, and the source notes that an average of the squared gradient can be exponentially small for an interpolating function.
- The class is any smoothly parametrized family, so the statement holds for no one model system or architecture. Its specialization to networks is [[a deep network that fits smoothly needs on the order of n d parameters]].
