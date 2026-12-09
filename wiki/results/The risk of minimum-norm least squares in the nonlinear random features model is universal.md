---
type: result
aliases: [The risk of minimum-norm least squares in the nonlinear random features model is universal]
summary: In the non-linear random features model of Hastie et al., the limiting bias and variance of minimum-norm least squares coincide with those of the isotropic linear model.
rigor: proved
kind: theorem
provenance: published
source: "[[hastie2022surprises]]"
locator: "Theorem 8"
assumes: ["[[Linear model with additive noise]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
quantity: ["[[Out-of-sample prediction risk]]"]
models: ["[[Random features model]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Take the non-linear random features model of [[hastie2022surprises]], Section 8: each input is a componentwise activation of the product of a random matrix and a standard Gaussian input vector, the activation is standardized and obeys a polynomial-growth bound, and the random matrix has independent centered entries of variance $1/d$ and is independent of the inputs $z_i$. As $n,p,d\to\infty$ with $\lambda\to0^+$, assume a well-specified linear model with coefficient vector $\beta$; for the Bayes-bias statement, draw $\beta$ from an isotropic prior with mean zero and covariance $r^2I_p/p$. Then the [[minimum-norm least squares estimator]]'s [[out-of-sample prediction risk]] has these almost sure components:

$$\lim_{\lambda\to0^+}\lim_{n,p,d\to\infty} V_X(\hat\beta_\lambda;\beta)=\frac{\sigma^2}{\gamma-1}\quad(\gamma>1),$$

$$\lim_{\lambda\to0^+}\lim_{n,p,d\to\infty} B_X(\hat\beta_\lambda)=\begin{cases}0 & \gamma<1,\\r^2(1-\gamma^{-1}) & \gamma>1.\end{cases}$$

These are the same component limits as in the isotropic linear model of [[Asymptotic risk of minimum-norm least squares with isotropic features]]. The limits are taken with $d\to\infty$ as well, and the source says that, as predicted by Theorem 8, the risk depends only on $p/n$ and not on $d/n$.

> [!notation]
> - $z_i$ — the standard Gaussian input vector from which random feature vector $x_i$ is built.
> - $V_X$ — the variance component of the risk in the source's notation.

```quote
Theorem 8.

Assume the model (1), (2), where each
$x_{i}=\varphi(Wz_{i})\in\mathbb{R}^{p}$, for $z_{i}\in\mathbb{R}^{d}$ having i.i.d. entries from $N(0,1)$, $W\in\mathbb{R}^{p\times d}$ having i.i.d. entries from
$N(0,1/d)$ (with $W$ independent of $z_{i}$), and is $\varphi$ an activation
function that acts componentwise. Assume that $|\varphi(x)|\leq c_{0}(1+|x|)^{c_{0}}$ for a constant $c_{0}>0$. Also, for $G\sim N(0,1)$, assume that
the standardization conditions hold: ${\mathbb{E}}[\varphi(G)]=0$ and
${\mathbb{E}}[\varphi(G)^{2}]=1$, ${\mathbb{E}}[G\varphi(G)]=0$.

Then for $\gamma>1$, the variance
satisfies, almost surely,

$$\lim_{\lambda\to 0^{+}}\,\lim_{n,p,d\to\infty}\,V_{X}(\hat{\beta}_{\lambda};\beta)=\frac{\sigma^{2}}{\gamma-1},$$

which is precisely as in the case of linear isotropic features, recall Theorem
1. Also, under a isotropic prior, namely ${\mathbb{E}}(\beta)=0$, $Cov(\beta)=r^{2}{{I}}_{p}/p$), the Bayes bias
$B_{X}(\hat{\beta}_{\lambda}):={\mathbb{E}}_{\beta}B_{X}(\hat{\beta}_{\lambda};\beta)$
satisfies, almost surely

$$\lim_{\lambda\to 0^{+}}\,\lim_{n,p,d\to\infty}\,B_{X}(\hat{\beta}_{\lambda})=\begin{cases}0&\text{for \(\gamma<1\)},\\
r^{2}(1-1/\gamma)&\text{for \(\gamma>1\)},\end{cases}$$

which is again as in the case of linear isotropic features, recall Theorem
1.
```

## Proof

In [[hastie2022surprises]], Section 8.2, by a comparison with the isotropic linear model through the standardization conditions, which make the first and second order statistics of $x_i$ match those of the isotropic model; the coordinates of $x_i$ are nevertheless highly dependent, being functions of only $d \ll p$ independent random variables.

## Remarks

- The source calls this a concrete example of the general *universality* phenomenon: the asymptotic risk does not change when the joint distribution of the inputs is replaced by a Gaussian with the same covariance.
- The bias limit is a Bayes bias, averaged over the isotropic prior on $\beta$, and not the bias of a fixed $\beta$.
- The features here are random functions of the inputs, like those of a [[Random features model]] at initialization; the input dimension $d$ is a separate size from the number of features $p$, which is what makes the model nonlinear in the inputs while still linear in the parameters.
- The source writes the activation `\varphi` and its constants `c_{0}`, as here; its `W` is the first-layer weight matrix and its `z` the latent input.