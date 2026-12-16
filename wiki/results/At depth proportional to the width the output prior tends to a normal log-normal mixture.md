---
type: result
summary: In a ReLU network in the NTK parametrization whose depth grows linearly with its width, the moments of the output at one input converge to those of a normal log-normal mixture; convergence in distribution is supported only empirically.
rigor: heuristic
provenance: published
source: "[[noci2021precise]]"
locator: "Section 5.1, Theorem 5.1"
assumes: ["[[NTK parameterization]]", "[[One fixed input example]]", "[[Bias-free Gaussian weights with per-layer variances]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a fully connected ReLU network with one output and $L - 1$ hidden layers, all of width $m$, no biases, and weights from [[Bias-free Gaussian weights with per-layer variances]] in the [[NTK parameterization]]: $\sigma_1^2 = 1$ and $\sigma_\ell^2 = 2/m$ for $\ell = 2, \dots, L$. Fix one input $x$ of norm one and let $f$ be the network's output over the weights. Let the depth grow with the width as $L = \gamma m^\beta$ for a fixed $\gamma > 0$.

- If $\beta < 1$, then $f$ converges in distribution to a centred Gaussian as $m \to \infty$: the width dominates and the [[Neural network Gaussian process (definition)|neural network Gaussian process]] limit is recovered, as at fixed depth.
- If $\beta = 1$, then every moment of $f$ converges to the moment of the same order of the normal log-normal mixture $Z = S \cdot A$, the product of a standard normal $S$ and an independent log-normal $A$ whose logarithm the source's Appendix C.5 takes to be normal with mean $-\tfrac{5}{4}\gamma$ and variance $\tfrac{5}{4}\gamma$ (Eqs. (216) and (217)): the $2k$-th moment of $Z$ is then $(2k-1)!!\,\mathrm{e}^{\frac{5}{2}\gamma k(k-1)}$, the same as the limit of the $2k$-th moment of $f$. The source proves the convergence of the moments and identifies them with those of $Z$; it notes that convergence in distribution does not follow, because there are no known results on the identifiability of $Z$, and reports separately that in Figures 2 and 3 at finite width the mixture captures the output's distribution to an excellent degree. What is proved is the convergence of the moments to those of $Z$; that the limit law is $Z$ is not proved by the moment computation, and the fit of the two distributions at finite width is what the source offers in its place.

```quote
For depth growing asymptotically at a slower rate than width ($L=\gamma m^{\beta}$ for $\beta<1$), we obtain the convergence in distribution since the Gaussian distribution is identified by its moments (See Theorem 30.2 in Billingsley, (1986)). For $\beta=1$, we can also prove convergence of the moments and identify them as arising from the normal log-normal mixture $Z$ (Yang,, 2008). Unfortunately, this does not suffice to conclude convergence in distribution as there are no known results on the identifiability of $Z$. Empirical evidence however, presented in Figure 2 and Figure 3, suggests that the normal log-normal mixture captures the distribution to an excellent degree of fidelity.
```

> [!notation]
> - $\gamma$ — the growth rate of the depth with the width, $L = \gamma m^\beta$.
> - $\beta$ — the exponent of the growth of the depth with the width, $L = \gamma m^\beta$.
> - $Z$ — the normal log-normal mixture: the product of a standard normal and an independent log-normal variable, the law whose moments the output tends to.
> - $A$ — the log-normal factor of $Z$: its logarithm is normal with mean $-\tfrac{5}{4}\gamma$ and variance $\tfrac{5}{4}\gamma$, the parameters the source's Eq. (217) takes, which give the $2k$-th moment $(2k-1)!!\,\mathrm{e}^{\frac{5}{2}\gamma k(k-1)}$ of Eq. (216).

## Derivation

In the source, Section 5.1 with Appendix C.5. All the moments of the output at finite width are computed in closed form through integral identities for the Meijer-G function; the moments of the ReLU output involve the moments of a binomial distribution with $m$ trials and success probability one half, and the leading coefficients of the resulting polynomials in $m$ identify the limits. For $\beta = 1$ the limit of the $k$-th moment factors into a Gaussian part and a log-normal part, and the source matches the two factors to the moments of $Z$; the matching of the moments is proved, and nothing more.

## Remarks

- The source's Theorem 5.1 states the two regimes; the log-normal parameters come from its Eq. (217), and the fourth moment of $Z$ computed from them is $3\mathrm{e}^{5\gamma}$, the value the source's Eq. (23) gives for the limit of the kurtosis of the output at $L = \gamma m$, matching the kurtosis of [[The kurtosis of a finite ReLU network output grows exponentially with depth over width]].
- The result is a limit statement about one input; at every finite width and depth the output is not Gaussian, and the kurtosis $3\left(\frac{m+5}{m}\right)^{L-1}$ of Eq. (22) of the source is above the Gaussian value $3$ at every finite width and falls to it as the width grows: the Gaussian value is approached from above.
- The source also reports that with the width fixed at $100$ and the depth increased from $1$ to $50$ through the parameter $\gamma = L/m$, the normal log-normal mixture fits the empirical distribution of the output well, in Figures 2 and 3; this fit is empirical, not proved.
