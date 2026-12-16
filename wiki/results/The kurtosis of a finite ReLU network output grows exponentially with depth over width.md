---
type: result
summary: The kurtosis of the output at one input of a finite fully connected ReLU network with Gaussian weights, in the NTK parametrization, is 3 times (1 + 5/m) raised to the depth minus one, so it grows with depth and falls with width.
rigor: proved
kind: theorem
provenance: published
source: "[[noci2021precise]]"
locator: "Section 5.2, Eq. (22)"
assumes: ["[[Bias-free Gaussian weights with per-layer variances]]", "[[One fixed input example]]", "[[NTK parameterization]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a fully connected network with the ReLU activation, one output, $L - 1$ hidden layers all of the same finite width $m$, no biases, and weights from [[Bias-free Gaussian weights with per-layer variances]] in the [[NTK parameterization]]: $\sigma_1^2 = 1$ and $\sigma_\ell^2 = 2/m$ for $\ell = 2, \dots, L$. Fix one input $x$ of norm one and let $f$ be the output of the network over the weights. Then the kurtosis of $f$ is

$$\kappa(f) = \frac{\mathbb{E}\bigl[(f - \mathbb{E}f)^4\bigr]}{\bigl(\operatorname{Var} f\bigr)^2} = 3 \left(\frac{m + 5}{m}\right)^{L - 1}.$$

The kurtosis increases with the depth $L$ and decreases with the width $m$: at fixed depth it tends to $3$, the kurtosis of a Gaussian, as the width grows, and when the depth grows with the width as $L = \gamma m$ it tends to $3 \mathrm{e}^{5\gamma}$, the kurtosis of the normal log-normal mixture of [[At depth proportional to the width the output prior tends to a normal log-normal mixture]].

```quote
We can calculate the kurtosis of a ReLU network analytically at any width, relying on closed-form results for the lower order moments of the Binomial distribution. [...] (22) Note how the kurtosis increases with depth $L$ and decreases with the width $m$, highlighting once again the opposite roles those two parameters take regarding the shape of the prior. As expected, for fixed depth $L$, the kurtosis converges to $3$, i.e. $\lim_{m\xrightarrow{}\infty}\kappa_{\text{ReLU}}(m,L)=3$, which is the kurtosis of a standard Gaussian variable $\mathcal{N}(0,1)$.
```

> [!notation]
> - $\kappa(f)$ — the kurtosis of the random variable $f$: its fourth central moment over the square of its variance.
> - $\gamma$ — the growth rate of the depth with the width, $L = \gamma m$; the source writes it as a power, `L = γ m^β`.

## Proof

In the source, Appendix C: all the moments of the output at finite width are computed in closed form through integral identities for the Meijer-G function, and the fourth and second moments are combined into the kurtosis; the limit at $L = \gamma m$ follows from the leading coefficients of the resulting polynomials.

## Remarks

- The source states the formula for the equally wide network with one output and the input normalized to unit norm; with per-layer variances other than the NTK scaling the constant changes but the moments stay computable by the same route.
- Kurtosis is only one aspect of the tails: a distribution can have kurtosis three and still be heavy tailed. The sub-Weibull statement of [[Units of a finite deep network with Gaussian weights are sub-Weibull with tail parameter half the depth]] bounds the whole tail, for a different weight prior, the one with a common variance and biases.
- The formula is exact at every finite width and depth; it is not an asymptotic correction.
