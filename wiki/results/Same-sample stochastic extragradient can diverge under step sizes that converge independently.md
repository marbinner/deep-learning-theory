---
type: result
summary: A uniformly Lipschitz monotone stochastic variational inequality exists on which same-sample stochastic extragradient diverges almost surely under step sizes that converge for independent samples.
rigor: proved
kind: theorem
provenance: published
source: "[[yoon2026same]]"
locator: "Section 4.2, Theorem 4.2; comparison with Proposition 2.17 and Section 1.3"
assumes: ["[[Same-sample stochastic extragradient]]", "[[The initial point is not the equilibrium]]", "[[The Theorem 4.2 counterexample is a stochastic monotone uniformly Lipschitz variational inequality]]", "[[The Theorem 4.2 counterexample is two-dimensional]]", "[[The Theorem 4.2 counterexample uses the DSEG step-size schedule]]"]
independent-of: [data, target, architecture]
about: ["[[Noise in alternating gradient updates]]", "[[Min-max optimization]]"]
review: draft
---

On an unbounded domain $\mathbb{R}^2$, for every fixed $0<\kappa<1/10$ there is a stochastic monotone and uniformly Lipschitz variational inequality with a unique solution $z^\star=0$ and a large enough $k_0$ such that, from every non-equilibrium start, [[Same-sample stochastic extragradient]] with step sizes

$$\hat\gamma_k=\frac{1}{\log(k+k_0)}, \qquad \gamma_k=\frac{\kappa}{k+k_0}$$

diverges to infinity in norm almost surely, and so does the weighted average of the extrapolated iterates. These step sizes satisfy the asymmetric DSEG conditions, for which independent-sample SEG converges almost surely under Assumptions 2.1, 2.2, 2.4 and 2.6 on monotone Lipschitz stochastic variational inequalities over $\mathbb{R}^d$ (Proposition 2.17 of the source).

```quote
#### 4.2 .

For every fixed $0<\eta<\frac{1}{10}$,
there exists a stochastic VIP on ${\mathcal{X}}=\mathbb{R}^{2}$ satisfying
Assumptions 2.1, 2.3
and 2.4 with unique solution $x_{\star}=0$, and a sufficiently large $k_{0}>1$ such that for every $x_{0}\neq 0$, S-SEG with step-sizes
$\hat{\gamma}_{k}=\frac{1}{\log(k+k_{0})},\gamma_{k}=\frac{\eta}{k+k_{0}}$,
which satisfy (DSEG), exhibits $\left\|x_{k}\right\|\to\infty$ almost surely.
Furthermore, denoting $\Gamma_{N}=\sum_{k=0}^{N}\gamma_{k}$ and $\overline{\hat{x}}_{N}^{\gamma}=\frac{1}{\Gamma_{N}}\sum_{k=0}^{N}\gamma_{k}\hat{x}_{k}$,
we have $\left\|\overline{\hat{x}}_{N}^{\gamma}\right\|\to\infty$ almost surely as $N\to\infty$.
```

> [!notation]
> - $z^\star$ — the unique solution of the variational inequality; the source writes $x_\star$.
> - $\hat\gamma_k$, $\gamma_k$ — the extrapolation and update step sizes at step $k$.
> - $\kappa$ — a fixed parameter of the DSEG step-size schedule; here $0<\kappa<1/10$; the source writes `\eta`.
> - $k_0$ — a positive integer chosen sufficiently large for the construction.

## Proof

Section 4.2 of [[yoon2026same]] constructs a two-dimensional linear stochastic operator from an orthogonal rotation and a random scalar sign. In complex coordinates the same-sample recursion is a random complex multiplication whose logarithmic growth has a positive drift under the stated step sizes, so the norm tends to infinity almost surely; a similar telescoping argument shows that the weighted average diverges as well.

## Remarks

- The source explains that the shared sample creates a bias term that does not vanish in expectation, and that the independence of the two samples is essential for the convergence mechanism of the DSEG step sizes (Section 1.3 and Section 2.2.3).
- The counterexample is for same-sample extragradient, not for alternating gradient descent-ascent with a shared minibatch; it shows that sharing a sample is not a universal stabilizer in the adjacent variational-inequality setting.
