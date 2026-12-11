---
type: result
summary: The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula
rigor: heuristic
provenance: published
source: "[[gerace2021generalisation]]"
locator: "Section 2.1, Eqs. (2.1)-(2.4)"
assumes: ["[[Hidden manifold model (definition)]]", "[[Inputs on a folded low-dimensional manifold]]", "[[Ridge penalty on the weights]]"]
models: ["[[Hidden manifold model]]"]
architectures: []
review: draft
---

Fit a generalised linear predictor $\hat{y}_w(x) = \hat{f}(x \cdot w)$ to the [[Hidden manifold model (definition)|hidden manifold dataset]] — the inputs $x^\mu = \varphi(F^\top q^\mu/\sqrt{D})$ with i.i.d. standard normal latents, and labels from a rule $r^0$ acting on the latent projection $q^\mu \cdot s^0/\sqrt{D}$ — by minimising the sum of a loss $\ell$ over the $n$ examples plus a ridge penalty of strength $\lambda \ge 0$, with the [[Exact minimizer of the training objective|exact minimizer]]. Let the number of samples $n$, the input dimension $d$ and the latent dimension $D$ grow together with the ratios $\alpha = n/d$ and $\gamma = D/d$ fixed — proportional asymptotics, with the source's own letters for the two ratios — and let the feature matrix $F$ satisfy the balance condition of the source, Eq. (1.7): sums of products of weights drawn from the Gibbs measure and of feature-matrix entries, rescaled by $1/\sqrt{d}$, stay of order one. Let the folding function have zero mean at a standard normal argument, $\kappa_0 = 0$. Then the generalisation error on a fresh example converges to

$$\lim_{n\to\infty}\varepsilon_{\mathrm{g}} = \mathbb{E}_{\lambda, \nu}\left[(r^0(\nu) - \hat{f}(\lambda))^2\right],$$

with $(\nu, \lambda)$ jointly Gaussian with zero mean and a $2 \times 2$ covariance assembled from four order parameters — the norm of the teacher direction, the norm of the fitted weights in the latent and in the input space, and their overlap — that solve a closed set of saddle-point equations depending on the loss, the penalty and the spectral density of the feature matrix.

```quote
Let F be a feature matrix satisfying the balance condition stated in eq. (1.7). Then, in the high-dimensional limit where $p,d,n\to\infty$ with $\alpha=n/p$, $\gamma=d/p$ fixed, the generalisation error, eq. (1.4), of the model introduced in Sec. (1.4) for $\sigma$ such that its integral over a centered Gaussian variable is zero (so that $\kappa_{0}=0$ in eq. (2.10)) is given by the following easy-to-evaluate integral: [...] The resulting expression is conjectured to be exact and, as we shall see, observed to be accurate even for relatively small dimensions in simulations.
```

> [!notation]
> - $r^0$ — the rule that maps the latent projection of an example to its label; the source writes it `f⁰`.
> - $s^0$ — the direction of the teacher in the latent space; the source writes it `θ⁰`.
> - $\hat{f}$ — the read-out that maps the predictor's field to its output.
> - $\varepsilon_{\mathrm{g}}$ — the generalisation error: the mean squared difference between the prediction and the label on a fresh example.
> - $\nu$ — the field of the teacher on a fresh example: the latent projection scaled by the teacher direction; of the two jointly Gaussian variables $(\nu, \lambda)$ it is the first, with the norm of the teacher direction as its variance.
> - $\kappa_0$ — the mean of the folding function at a standard normal argument.
> - $\alpha$ — the ratio of samples to input dimension, $n/d$; the source's `n/p`.
> - $\gamma$ — the ratio of latent to input dimension, $D/d$; the source's `d/p`.

## Proof

In the source, Section 2.1 with the derivation in Appendix C: a replicated Gaussian equivalence theorem (Appendix B, Theorem 1) reduces the high-dimensional optimisation to the four scalar order parameters, whose saddle-point equations follow from the replica-symmetric ansatz.

## Remarks

- The replica computation is a heuristic of statistical physics: the authors state that the expression is conjectured to be exact, that it reproduces the rigorous result known for Gaussian projections and ridge regression, and that proving it in broader generality remains a challenge (Section 2). Simulations agree already at input dimension 200 (Figure 1).
- The theorem states the formula for any label rule $r^0$ and read-out $\hat{f}$ and any loss $\ell$, provided the folding function has zero mean at a standard normal argument ($\kappa_0 = 0$), the condition of the theorem; the authors conjecture the formula to be exact for convex losses $\ell$, and note that for non-convex losses replica symmetry breaking may be needed for an exact expression, which they leave for future work (Section 1.2). It holds for the folding functions the paper applies — the sign function and the error function, both of odd symmetry, whose $\kappa_0$ vanishes (Section 2.1, Eq. (2.10)) — and the paper computes the square and logistic losses, which are strictly convex, so the optimisation has a unique solution (Section 1.1, Appendix A.2).
- The predictor is a generalised linear model on the folded inputs, not a trained network: the result says nothing about feature learning ([[gerace2021generalisation]], Section 3.3).