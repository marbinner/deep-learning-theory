---
type: result
summary: "Once phase retrieval with power-law input variances fits the labels, the error of the weights falls as a sum of exponentials, one for each input direction, at a rate proportional to the variance along it."
rigor: proved
kind: theorem
provenance: published
source: "[[braun2025fast]]"
locator: "Theorem 2, Appendix D"
assumes: ["[[Gaussian covariates with a power-law covariance spectrum of unit trace]]", "[[A phase retrieval signal drawn from a Gaussian and scaled to unit variance of its projection]]", "[[Gradient flow of one squared neuron on the population squared loss of phase retrieval]]", "[[Unit-norm start with overlaps of order one over the square root of the dimension in anisotropic phase retrieval]]", "[[Input dimension large at a fixed exponent of the covariance]]", "[[Squared loss]]"]
uses: ["[[Phase retrieval with power-law inputs fits the labels while the weak directions are still unlearned]]"]
models: ["[[Phase retrieval]]", "[[Learning a single neuron]]"]
about: ["[[Late discovery of a weak feature]]", "[[Learning order from the data distribution]]", "[[Neural scaling laws]]"]
review: draft
---

Take the setting of [[Phase retrieval with power-law inputs fits the labels while the weak directions are still unlearned]], with input variances $\gamma_i \propto i^{-a}$, and let $T_2$ be the time at which its two overlaps are within $\varepsilon$ of one. Let $M_t = \frac{1}{d}\min_\pm \lVert \theta_t \pm \theta^\star \rVert^2$ be the error of the weights. For every $s \ge 0$,

$$M_{T_2 + s} = \bigl(1 + O(\varepsilon)\bigr)\, M_{T_2} \sum_{i=1}^d \beta_i \exp(-16 \gamma_i s) + O(\varepsilon^2 s^2 / d),$$

where $\beta_i$ is the share of direction $i$ in the squared error of the weights at $T_2$. The sum is at most a constant times its value $D(s)$ for equal shares $\beta_i = 1/d$. For equal shares, let $r = (16\, \gamma_1 s)^{1/a}$, which is about the number of directions learned by the time $s$. Then

$$1 - D(s) \approx \Gamma(1 - 1/a)\, \frac{r}{d} \quad \text{for } 1 \ll r \ll d, \qquad D(s) \le \exp(-16\, \gamma_d\, s) \quad \text{for } r \gtrsim d.$$

In this approximation the number of directions that have been learned grows as $s^{1/a}$, and all of them are learned only after a time of order $d^a$.

```quote
Under the assumptions of Theorem 1, the MSE satisfies for every $\tau\geq 0$, [...] Thus, the plateau persists until $T_{2}$, after which the MSE decays at a rate controlled by the spectral tail. The exponent $a$ determines the slope of this decay on log–log scales, accounting for the scaling laws observed in Fig. 1.
```

```figure
id: phase-retrieval-weight-error-spectrum
title: Share of the weight error that is left against the time *s* after the labels are fitted
about: The sum of exponentials D(s) of the theorem for equal shares of the error, (1/d) · Σ exp(−16 γ_i s), with the input variances γ_i proportional to i^(−a) and adding up to one. The time s starts when the two overlaps have reached one up to ε, and runs from 0.01 to 1,000,000. The error term of the theorem, which grows with s, is not in the figure. The vertical line is the time d^a.
x: time since the labels are fitted *s* | 0.01 .. 1000000 | log
y: share of the initial weight error | 0 .. 1.05
control: a | exponent of the input variances *a* | 1.1 .. 3 step 0.1 | 1.5
control: d | input dimension *d* | 50, 100, 200, 400 | 200
let: z = sum(i, 1, d, i^(-a))
series: weight error | sum(i, 1, d, exp(-16 * i^(-a) * x / z)) / d
rule: x = d^a | the time d^a
```

> [!notation]
> - $a$ — the exponent with which the input variances fall.
> - $M_t$ — the squared error of the weights divided by the dimension, up to the sign that the labels do not determine.
> - $s$ — the time since $T_2$; the source writes it `τ`.
> - $\varepsilon$ — the accuracy of the overlaps at the time $T_2$.
> - $\beta_i$ — the share of direction $i$ in the squared error of the weights at time $T_2$; the source writes it `π_i`.
> - $D(s)$ — the sum of exponentials for equal shares.
> - $r$ — the number of directions that have been learned, up to a constant.
> - $\Gamma$ — the gamma function.
> - $T_2$ — the time at which both overlaps are within $\varepsilon$ of one.

## Proof

In the source, Appendix D. When both overlaps equal one, the equation of the weights is linear and splits into one equation for each input direction, $\mathrm{d}(\theta_i - \theta_i^\star)/\mathrm{d}t = -8 \gamma_i (\theta_i - \theta_i^\star)$. The deviation of the overlaps from one is a perturbation of order $\varepsilon$, which gives the error term. The sum of exponentials is compared with an integral.

## Remarks

- **This is a law for the weights and not for the loss.** The prediction error is already small at $T_2$. The weights matter if the model is used on inputs with other variances.
- **It is not a power-law decay of the error.** In the middle regime the error stays close to its value at $T_2$, and it is the drop $1 - D(s)$ that follows a power of time.
- **What the error term leaves open.** The term $O(\varepsilon^2 s^2/d)$ grows with time, so the formula alone says nothing about late times. The proof has a better bound for them (Appendix D.2.2): for every $s$, the error $M_{T_2+s}$ differs from $M_{T_2} \sum_i \beta_i \exp(-16\gamma_i s)$ by at most $O(\varepsilon)$. The weights are thus known to follow the sum down to an error of order $\varepsilon$. How they go on below that level is not shown, and there the factor $1 + O(\varepsilon)$ is more than the proof gives.
- The source defines the factor of the error term in two ways that differ by a factor $d$ (Sections 3.3 and 4.2). This note uses the one that its proof uses, in Appendix D.2, and drops a factor that stays bounded.
- The signal is random, and the bounds on the shares $\beta_i$ hold with high probability over it (Proposition 14).
