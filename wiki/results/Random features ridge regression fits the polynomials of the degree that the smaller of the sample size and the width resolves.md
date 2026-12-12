---
type: result
summary: "On the sphere, random features ridge regression with a generic activation has the test error of fitting the polynomial part of the target up to the degree that the smaller of the sample size and the number of features resolves."
rigor: proved
kind: theorem
provenance: published
source: "[[mei2022hypercontractivity]]"
locator: "Theorem 2"
assumes: ["[[Inputs uniform on the sphere]]", "[[First-layer weights uniform on the sphere]]", "[[Gaussian label noise]]", "[[Squared loss]]", "[[Random features model (definition)]]", "[[Exact minimizer of the training objective]]", "[[Activation with non-zero Hermite coefficients up to the resolved degree]]", "[[Sample size and width between powers of the dimension and a power apart]]"]
supports: ["[[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]]"]
models: ["[[Random features model]]"]
about: ["[[Limitations of the kernel regime]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$, and the labels $y_i = f^\star(x_i) + \varepsilon_i$ with [[Gaussian label noise]] of variance $\sigma^2 > 0$, for any target $f^\star$ that is square-integrable on the sphere. Fit the [[Random features model (definition)|random features model]] with $m$ features $\varphi(\langle x, w_j \rangle / \sqrt{d})$, whose first-layer weights $w_j$ are [[First-layer weights uniform on the sphere|uniform on the same sphere]], by ridge regression on the output weights with the penalty $(\lambda / m)$ times their squared norm, $\lambda = 0$ included, which is the interpolating fit of least norm. Let the activation have [[Activation with non-zero Hermite coefficients up to the resolved degree|non-zero Hermite coefficients up to the resolved degree]], and let the sample size and the number of features lie [[Sample size and width between powers of the dimension and a power apart|between powers of the dimension and a power apart]], with $k$ the degree that the smaller of the two resolves: $d^{k+\gamma} \le \min(n, m) \le d^{k+1-\gamma}$. If $m \ge n d^{\gamma}$, let the penalty be bounded, $\lambda = O(1)$; if $n \ge m d^{\gamma}$, let it be $\lambda = O(n / m)$. Then for every $\tau > 0$ the test error $R$, the mean squared distance between the fit and the target on a fresh input, satisfies

$$R = \lVert \Pi_{> k} f^\star \rVert_{L_2}^2 + o_{d,\mathbb{P}}(1) \cdot \Bigl( \lVert f^\star \rVert_{L_2}^2 + \lVert \Pi_{> k} f^\star \rVert_{L^{2+\tau}}^2 + \sigma^2 \Bigr) .$$

The fit learns the part of the target of degree at most $k$ and none of the rest, as a polynomial regression of degree $k$ would. Whichever of the two sizes is smaller sets the degree: more features than samples do not raise it, and neither do more samples than features.

> [!notation]
> - $\Pi_{> k}$ — the orthogonal projection of a function onto the part above degree $k$, on the sphere.
> - $\gamma$ — a positive constant, however small.
> - $\tau$ — a positive constant, however small, by which the norm of the remainder is taken above $L_2$.
> - $\varepsilon_i$ — the noise added to the label of example $i$.

```quote
Assume $d^{{\mathsf{s}}+\delta_{0}}\leq n\leq d^{{\mathsf{s}}+1-\delta_{0}}$ and $d^{{\mathsf{S}}+\delta_{0}}\leq N\leq d^{{\mathsf{S}}+1-\delta_{0}}$ for fixed integers ${\mathsf{s}},{\mathsf{S}}$ and for some $\delta_{0}>0$. Let $\{\bar{\sigma}_{d}\}_{d\geq 1}$ satisfy Assumption 3 at level $({\mathsf{s}},{\mathsf{S}})$. Then the following hold for the test error of RFRR (see Eq. (17)):
[...]
Assume $N\geq nd^{\delta}$ for some $\delta>0$. Then for any regularization parameter $\lambda=O_{d}(1)$ (including $\lambda=0$ identically), any $\eta>0$ and $\varepsilon>0$, we have, with high probability,
[...]
Assume $n\geq Nd^{\delta}$ for some $\delta>0$. Then, for any regularization parameter $\lambda=O_{d}(n/N)$ (including $\lambda=0$ identically), $\eta>0$ and $\varepsilon>0$, we have, with high probability,
[...]
Notice that the sample size $n$ and the number of neurons $N$ play a nearly symmetric role in this statement, and the smallest of the two determines the test error.
```

## Proof

In the source, Theorem 2 follows from its general Theorem 1, which holds for any feature map that satisfies a concentration property and a spectral gap at the levels of the sample size and of the number of features (Assumptions 1 and 2); Section 2.4 and Appendix D of the source check these for inner-product activations on the sphere and the hypercube. The proof rests on the hypercontractivity of the low-degree polynomials on these spaces and on the concentration of the kernel matrix, from which the source takes its title.

## Remarks

- The source writes the number of features `N`, the two degrees `s` and `S` and the projection `\overline{P}_{>s}`, and states the two cases with the degree of the sample size when the features are more numerous and the degree of the features when the samples are; this note writes $m$ for the number of features ([[Notation for data and models]]) and states both cases with the degree $k$ of the smaller size. Its error term, "for any $\eta > 0$ and $\varepsilon > 0$, with high probability, within $\varepsilon$ times", is written here as $o_{d,\mathbb{P}}(1)$, with $\tau$ for the source's `\eta`, which is the learning rate in this wiki.
- The test error is the source's Eq. (17): the mean squared error against the target, with the noise of a fresh label left out.
- The result proves the conjecture [[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]] of [[ghorbani2021linearized]] for noisy labels, a generic activation and sizes that are a power of the dimension apart. It does not cover the noiseless labels of the conjecture, since the theorem asks for $\sigma > 0$, nor sizes within a factor $d^{o(1)}$ of each other: there the fit interpolates at its threshold, and with $\lambda = 0$ the source's own simulation in Figure 1 shows the test error peak at $m \approx n$.
- The source proves the same statement for inputs and weights uniform on the hypercube $\{-1, +1\}^d$, with an extra condition on a high derivative of the activation.
- Its limit of infinitely many features is kernel ridge regression, for which [[Kernel ridge regression attains the lower bound of kernel methods]] gives the error with the degree of the sample size alone.
