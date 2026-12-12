---
type: result
summary: In sparse linear regression with Gaussian design, the population risk of the minimum l1-norm interpolator falls, then rises, then falls again as the number of features per sample grows, for a small enough sparsity ratio.
rigor: proved
kind: theorem
provenance: published
source: "[[li2021minimum]]"
locator: "Theorem 1, with Theorem 2"
assumes: ["[[Gaussian inputs with an isotropic covariance]]", "[[Gaussian label noise]]", "[[Linear regression (definition)]]", "[[Linear sparsity]]", "[[Minimum l1-norm interpolator]]", "[[More parameters than samples]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
shows: ["[[Multiple descent of a risk curve]]"]
quantity: ["[[Population risk]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider [[Linear regression (definition)|linear regression]] with $p$ features and $n$ samples, $p>n$, fitted by the [[Minimum l1-norm interpolator|minimum $\ell_1$-norm interpolator]]. Let the inputs be [[Gaussian inputs with an isotropic covariance|Gaussian with an isotropic covariance]] and the labels carry [[Gaussian label noise]] of variance $\sigma^2$. Let the target coefficients have [[linear sparsity]] with ratio $s$ and magnitude $M$, and let $n,p \to \infty$ with $n/p = \delta \in (0,1)$ fixed. Then there are constants $1 < c_1 < c_2 < \infty$ such that the [[population risk]] of the interpolator, as a function of $p/n$,

- decreases on $(1, c_1)$ and on $(c_2, \infty)$;
- tends to the risk of the zero estimator as $p/n \to \infty$;
- and, for every fixed signal-to-noise ratio, increases on some subinterval of $(c_1, c_2)$ whenever the sparsity ratio $s$ is below a threshold $s^\star$ that depends on the signal-to-noise ratio.

```quote
#### Theorem 1 (Shape of the risk curve) .

Suppose that $0<\delta<1$, and fix $n=\delta p$.
Assume i.i.d. Gaussian design, i.i.d. Gaussian noise, and linear sparsity
(to be made precise in Section 2.1).
Then the generalization error (cf. (3)) of the minimum $\ell_{1}$-norm interpolator (4) satisfies the following properties:

[...]

There exist two constants $1<\eta_{1}<\eta_{2}<\infty$ such that $\mathsf{Risk}(\widehat{\bm{\theta}}^{\mathsf{Int}};\delta)$ decreases with $p/n$ within the range $p/n\in(1,\eta_{1})\cup(\eta_{2},\infty)$.

[...]

$\mathsf{Risk}(\widehat{\bm{\theta}}^{\mathsf{Int}};\delta)$ approaches the risk of the zero estimator (i.e., $\mathsf{Risk}(\bm{0})$)
as $p/n$ tends to infinity.

[...]

For any fixed signal-to-noise ratio (to be defined precisely in (12)), there exists a constant $\epsilon^{*}>0$ such that
if the sparsity ratio $\epsilon$ obeys $\epsilon<\epsilon^{*}$, then one can find a region within the range $p/n\in(\eta_{1},\eta_{2})$ such that $\mathsf{Risk}(\widehat{\bm{\theta}}^{\mathsf{Int}};\delta)$ increases with $p/n$.
```

> [!notation]
> - $c_1$, $c_2$ — the two aspect ratios between which the risk rises; the source writes them $\eta_1$ and $\eta_2$.
> - $s^\star$ — the threshold on the sparsity ratio below which the risk rises between $c_1$ and $c_2$.

## Proof

In the source, Theorem 2 characterises the limiting risk as the solution of a system of two nonlinear equations, and Theorem 1 is deduced from the analysis of that system in Section 3. The system is solved by approximate message passing, whose state evolution gives the two equations.

## Remarks

- The source writes the interpolator as `\widehat{\bm{\theta}}^{\mathsf{Int}}` and its risk as `\mathsf{Risk}`. Its risk includes the noise variance $\sigma^2$, which is the [[population risk]] with the squared loss; this note names that quantity.
- The source writes the two aspect ratios as `\eta_1` and `\eta_2`; this note writes $c_1$ and $c_2$, because $\eta$ is the learning rate in the wiki.
- Below the interpolation threshold, $p<n$, the risk follows the classical curve of least squares. Together with the fall, rise and fall above the threshold, this gives the triple descent that the paper reports.
- The increase between $c_1$ and $c_2$ need not occur when the sparsity ratio is large: part (d) of the theorem gives a threshold below which the risk decreases at a given aspect ratio.
