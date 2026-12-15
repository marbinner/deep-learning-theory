---
type: result
summary: Continuing Phase I from weak recovery yields overlap one minus the accuracy target, and ridge regression on fresh samples gives population squared error of order the square of that accuracy target.
rigor: proved
kind: theorem
provenance: published
source: "[[lee2024neural]]"
locator: "Theorem 2 and Proposition 5"
assumes: ["[[Single-index models (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Noiseless labels]]", "[[Polynomial single-index link]]", "[[Dimension tending to infinity]]", "[[Two-layer network (definition)]]", "[[Small random-sign readout with spherical first layer]]", "[[Polynomial activation with positive Hermite moments]]", "[[Sign-aligned polynomial activation coefficients]]", "[[Batch-reuse two-phase SGD]]", "[[Squared loss]]"]
models: ["[[Single-index models]]", "[[Two-layer network]]"]
about: ["[[Data reuse in multi-index learning]]"]
review: draft
---

Consider the setting and algorithm of the weak-recovery theorem for a polynomial single-index target, and assume in addition that the Hermite coefficients of the activation agree in sign with those of the link over the degrees of the link. Let $\varepsilon \in (0,1)$ be the accuracy target. Starting from a unit whose overlap with the target direction is at least a positive constant, after another number of Phase-I steps of order $d/\varepsilon^2$ times polylogarithmic factors, with suitable step sizes and interpolation coefficient equal to one, the unit has overlap greater than $1-\varepsilon$ with the target direction with high probability.

Then, after Phase I terminates, with a width of order $\varepsilon^{-1}$ times a polylogarithmic factor, a suitable ridge penalty, and a fresh Phase-II sample of size of order the fourth power of the width times $\varepsilon^{-4}$ and a polylogarithmic factor, the predictor output by Phase II has population squared error at most a constant times $\varepsilon^2$ with probability tending to one as the dimension grows.

```quote
For student neurons satisfying Assumptions 2, 3 and parameter $\boldsymbol{w}_{j}$
starting from nontrivial overlap $c>0$ specified in Theorem 1, if Phase I of Algorithm 1 continues for $2T_{1,2}=\tilde{\Theta}_{d}(d\varepsilon^{-2})$ steps with hyperparameters $\eta^{t}=\tilde{O}_{d}(Nd^{-1}\varepsilon)$, $\xi^{t}=1$, we achieve $\big\langle\boldsymbol{w}_{j}^{2(T_{1,1}+T_{1,2})},\boldsymbol{\theta}\big\rangle>1-\varepsilon$ with high probability.

[...]

#### Proposition 5 .

After Phase I terminates, for suitable $\lambda>0$, the output of Phase II satisfies

$$\mathbb{E}_{\boldsymbol{x}}[(f_{\hat{\boldsymbol{\Theta}}}(\boldsymbol{x})-f_{*}(\boldsymbol{x}))^{2}]\lesssim\varepsilon^{2}.$$

with probability 1 as $d\to\infty$, if we set
$T_{2}=C(q)N^{4}\mathrm{polylog}(d)\varepsilon^{-4}$, $N=C(q)\mathrm{polylog}(d)\varepsilon^{-1}$ for some constant $C(q)$ depending on the target degree $q$.
```

> [!notation]
> - $\varepsilon$ — the accuracy target of strong recovery; the population squared error is of order its square.

## Proof

The source proves Theorem 2 by analysing the overlap dynamics after weak recovery: once the overlap is bounded away from zero, the sign condition makes the population derivative of the overlap positive along the trajectory, and the interpolation coefficient equal to one removes the normalization error that would otherwise scale with the dimension. Proposition 5 is proved in Section 4.3 and Appendix B.6: a certificate second layer with small norm approximates the link using the random biases, and a Rademacher argument bounds the population loss of the ridge-regression output on fresh samples.

## Remarks

- The source writes the data model with additive label noise; this note states the noiseless special case where that noise is zero.
- The two statements together are the source's end-to-end guarantee for polynomial links: weak recovery gives an overlap of inverse polylogarithmic size, strong recovery amplifies it to $1-\varepsilon$, and ridge regression turns the learned first layer into a predictor with population squared error of order $\varepsilon^2$. Choosing $\varepsilon$ inverse polylogarithmic in $d$ makes the total sample and runtime complexity $O(d)$ times polylogarithmic factors.
- The source writes the accuracy target as $\varepsilon$, the step size as $\eta^t$, the interpolation coefficient as $\xi^t$, the width as `N`, the output direction as `\theta`, and the degree as `q`. This note keeps $\varepsilon$, writes the width $m$ in prose, and keeps the source notation in the quotation.
- The source's derivation uses the sign condition of Assumption 3 only to ensure the population overlap grows after weak recovery; it notes that randomizing the Hermite coefficients of the activation lets a constant fraction of units satisfy both Assumption 2 and Assumption 3 for any polynomial link (Lemma 4).
