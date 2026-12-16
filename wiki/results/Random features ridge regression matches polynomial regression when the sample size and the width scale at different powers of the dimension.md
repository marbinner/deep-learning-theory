---
type: result
summary: "On the sphere with noiseless labels, random feature ridge regression has the test error of the projection above the smaller non-integer exponent when the sample size and width scale at distinct powers of the input dimension."
rigor: proved
kind: theorem
provenance: published
source: "[[hu2024asymptotics]]"
locator: "Theorem 1 and Definition 2(2)-(3)"
assumes: ["[[Inputs uniform on the sphere]]", "[[First-layer weights uniform on the sphere]]", "[[Noiseless labels]]", "[[Squared loss]]", "[[Random features model (definition)]]", "[[Exact minimizer of the training objective]]", "[[Activation with nonzero Hermite coefficients up to a level and a nonzero tail]]", "[[Target with deterministic low-degree part and random high-degree coefficients]]", "[[Sample size and width scale as powers of the input dimension]]"]
supports: ["[[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]]"]
models: ["[[Random features model]]"]
about: ["[[Limitations of the kernel regime]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$ and the labels be noiseless ([[Noiseless labels]]). Let the width $m$ and sample size $n$ scale as powers of the input dimension as in [[Sample size and width scale as powers of the input dimension]], with exponents $\kappa_1 \ne \kappa_2$ whose smaller value is not an integer; write $k = \lfloor \min(\kappa_1,\kappa_2) \rfloor$, so the level is $s = \lceil\min(\kappa_1,\kappa_2)\rceil = k+1$. Let the activation $\varphi$ of the [[Random features model (definition)|random features model]] satisfy [[Activation with nonzero Hermite coefficients up to a level and a nonzero tail]] at level $s$, and let the target satisfy [[Target with deterministic low-degree part and random high-degree coefficients]] at level $s$. Fit the model with $m$ features $\varphi(\langle x,w_j\rangle/\sqrt{d})$, whose first-layer weights $w_j$ are [[First-layer weights uniform on the sphere|uniform on the sphere]] of radius $\sqrt{d}$, by ridge regression on the output weights minimizing
$$\sum_{i=1}^{n}\bigl(y_i-f(x_i;a)\bigr)^2+\lambda\lVert a\rVert_2^2$$
at its exact minimizer ([[Exact minimizer of the training objective]]), with any fixed $\lambda > 0$ on this sum of squared errors.

Then the test error $R$ of the fit satisfies

$$\mathbb{E}\left| R - \left( F_s^2 + F_{>s}^2 \right) \right| = o_d(1),$$

where the expectation is over the training inputs, the random features and the random target coefficients. Since $F_s^2 + F_{>s}^2 = \mathbb{E}\lVert\Pi_{>s-1}f^\star\rVert_{L_2}^2 = \mathbb{E}\lVert\Pi_{>k}f^\star\rVert_{L_2}^2$, this is the test error of fitting a polynomial of degree $k$: for a typical target the fit learns the projection through degree $k$ and none of the harmonics above it. Whichever of the two sizes has the smaller exponent sets the degree.

> [!notation]
> - $\Pi_{>k}$ — the orthogonal projection onto the spherical harmonics of degree above $k$.

```quote
The asymptotic test/training errors and (normalized) squared
$\ell_{2}$ norm of ${\hat{\bm{a}}}_{\lambda}$ are given by

$\displaystyle{\sf R}_{{\sf test}}=$
$\displaystyle~\left(F_{\ell}^{2}\cdot\mathcal{B}_{{\sf test}}+F_{>\ell}^{2}\right)+\left(F_{>\ell}^{2}+\rho_{\varepsilon}^{2}\right)\cdot{\mathcal{V}}_{{\sf test}}\,,$
[...]
If $\kappa_{2}<\ell$, then $\mathcal{B}_{{\sf test}}=1$, ${\mathcal{V}}_{{\sf test}}=0$, and $\alpha_{c}$ only depends on $(\zeta,\bar{\lambda})$.

- (3)

Underparametrized regime $\kappa_{1}<\kappa_{2}$: in this regime,

$\displaystyle\mathcal{B}_{{\sf test}}=$
$\displaystyle\begin{cases}\frac{1}{2}\Big[1-\psi_{1}-\zeta^{-2}+\sqrt{(1+\psi_{1}+\zeta^{-2})^{2}-4\psi_{1}}\Big]&\text{if }\;\kappa_{1}=\ell\,,\\
1&\text{if }\;\kappa_{1}<\ell\,,\end{cases}$

(29)

$\displaystyle{\mathcal{V}}_{{\sf test}}=$
$\displaystyle~0\,,$

$\displaystyle\alpha_{c}=$
$\displaystyle~1\,,$
[...]
If $\kappa_{1}=\ell$, then $\mathcal{B}_{{\sf test}}$ only depends on $(\psi_{1},\zeta)$. Otherwise $\mathcal{B}_{{\sf test}}$, ${\mathcal{V}}_{{\sf test}}$, and $\alpha_{c}$ are constants independent of the parameters of the problem.
```

## Proof

In the source, Theorem 1 is proved in Section 4 by expressing the random feature ridge regression risk through the Stieltjes transform of a block kernel matrix and evaluating its fixed points; the critical and non-critical formulas are collected in Definition 2. In both non-critical cases $\kappa_1 \ne \kappa_2$ with the smaller exponent below $s$, Definition 2 gives $\mathcal{B}_{\mathrm{test}} = 1$ and $\mathcal{V}_{\mathrm{test}} = 0$. With noiseless labels the noise variance is zero, so the formula of Definition 2 for the test error reduces to $F_s^2 + F_{>s}^2$. Assumption 2 gives $\mathbb{E}\lVert\Pi_{>s-1} f^\star\rVert_{L_2}^2 = F_s^2 + \sum_{j \ge s+1} F_j^2 = F_s^2 + F_{>s}^2$, which yields the identity in the statement.

## Remarks

- The source states the result for $p$ random features, level `\ell`, constants `F_{\ell}` and `F_{>\ell}`, and activation $\sigma$; this note writes $m$ for the features, $s$ for the level, $F_s$ and $F_{>s}$ for the constants, and $\varphi$ for the activation, following [[Notation for data and models]] and [[Notation for losses and risks]]. The source uses unit first-layer weights and features $\sigma(\langle x,w_j\rangle)$ on inputs of radius $\sqrt{d}$ (Section 1 and Appendix A), and penalizes the sum of squared errors by $\lambda\lVert a\rVert_2^2$ (Eqs. (2)-(3)). Rescaling the weights by $\sqrt{d}$ gives the radius-$\sqrt{d}$ weights and features $\varphi(\langle x,w_j\rangle/\sqrt{d})$ used here. The source's objective is $n$ times the averaged squared error plus $\lambda\lVert a\rVert_2^2$, so its penalty on the averaged loss is $\lambda/n$; a fixed source penalty corresponds to an averaged-loss penalty $\lambda/n$, not to a fixed averaged-loss penalty $\lambda>0$ (a fixed averaged-loss penalty would correspond to the source penalty $n\lambda$, which grows with $n$ and is not covered by Theorem 1). The statement above uses the source's fixed $\lambda>0$ on the sum of squared errors.
- The source's theorem allows independent zero-mean label noise of finite fourth moment; this note states the noiseless case of the conjecture. In the non-critical regime $\mathcal{V}_{\mathrm{test}} = 0$, so the noise term drops out for every such noise as well.
- Together with [[Random features ridge regression fits the polynomials of the degree that the smaller of the sample size and the width resolves]], this supports [[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]] when the two sizes have distinct exponents and the smaller exponent is non-integer. The source's target condition randomizes the high-degree coefficients, so it proves the statement for typical targets rather than every fixed target sequence; the earlier theorem of [[mei2022hypercontractivity]] gives the pointwise statement with Gaussian noise when the two exponents are distinct and both non-integer.
- The equal-exponent case, which the conjecture also includes when both exponents equal a non-integer between two consecutive integers, is not covered by this result; it is [[At equal power scaling the test error of random features ridge regression peaks at interpolation and differs from the projection]], which the source shows has a different asymptotic error.
