---
type: result
summary: Reusing one sample in both extragradient steps gives linear convergence to a noise-dependent neighborhood for strongly monotone variational inequalities with an unbiased sampled operator and bounded variance at the solution.
rigor: proved
kind: theorem
provenance: published
source: "[[mishchenko2020revisiting]]"
locator: "Theorem 2, with Algorithm 1 and Assumption 4"
assumes: ["[[A strongly monotone variational inequality with bounded noise at the solution]]", "[[Same-sample stochastic extragradient]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Noise in alternating gradient updates]]", "[[Min-max optimization]]"]
review: draft
---

Run [[Same-sample stochastic extragradient]] with step size $\eta\le 1/(2G)$ on a variational inequality with a [[A strongly monotone variational inequality with bounded noise at the solution|proper lower semi-continuous strongly convex regularizer, unbiased almost surely monotone and $G$-Lipschitz sampled operator, and bounded variance at the solution]]. Then for every step $t$,

$$\mathbb{E}\lVert z_t-z^\star\rVert^2\le\left(1-\frac{2\eta\mu}{3}\right)^t\lVert z_0-z^\star\rVert^2+\frac{3\eta\varsigma^2}{\mu},$$

where $z^\star$ is the solution of the variational inequality. The first term decays geometrically, and the second is a noise floor proportional to the step size and variance. When the sampled operator has zero variance at the solution, the second term vanishes and the bound is a linear convergence rate.

```quote
#### Theorem 2 .

Assume that $g$ is a $\mu$-strongly convex function, operator
$F(\cdot;\xi)$ is almost surely monotone and $L$-Lipschitz,
and that its variance at the optimum $x^{*}$ is bounded by constant, $\mathbb{E}\|F(x^{*};\xi)-F(x^{*})\|^{2}\leq\sigma^{2}$. Then, for any $\eta\leq\nicefrac{{1}}{{(2L)}}$

$\displaystyle\mathbb{E}\|x^{t}-x^{*}\|^{2}\leq\left(1-\nicefrac{{2\eta\mu}}{{3}}\right)^{t}\|x^{0}-x^{*}\|^{2}+\nicefrac{{3\eta\sigma^{2}}}{{\mu}}.$

[...]

In any case, throughout the work we assume that we sample unbiased estimates $F(\cdot;\xi)$ of $F(\cdot)$ such that $\mathbb{E}_{\xi}F(\cdot;\xi)=F(\cdot)$.
```

> [!notation]
> - $z_t$ — the iterate at step $t$; the source writes $x^t$.
> - $z^\star$ — the solution of the variational inequality; the source writes `x^*`.
> - $G$ — the Lipschitz constant of the sampled operator.
> - $g$ — the $\mu$-strongly convex regularizer.
> - $\varsigma^2$ — the variance of the sampled operator at the solution.

## Proof

The source proves the theorem in Appendix A (proof of Theorem 2) by writing the same-sample update as a proximal extragradient step and using unbiasedness, monotonicity and Lipschitzness of the sampled operator together with the bounded variance at the solution.

## Remarks

- The source motivates the same-sample rule in Section 2: with one sample in both steps the update approximates the implicit update of the sampled operator, whereas two independent samples do not seem to approximate an implicit update of any operator.
- The result is about the extragradient method, not alternating gradient descent-ascent, and its linear rate uses the strongly convex regularizer in Theorem 2; the paper's Theorem 3 separately gives a merit-function bound for convex, not necessarily strongly convex, regularizers.
