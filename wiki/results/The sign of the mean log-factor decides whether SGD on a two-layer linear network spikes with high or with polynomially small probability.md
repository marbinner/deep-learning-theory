---
type: result
summary: "In a two-layer linear network on scalar inputs with labels zero, SGD with one example per step has a large loss spike with high probability if a mean logarithm is positive, and with a polynomially small one if it is negative."
rigor: proved
kind: theorem
provenance: published
source: "[[gess2026large]]"
locator: "Section 1.2, Theorem 1"
assumes: ["[[Two-layer linear network (definition)]]", "[[Scalar inputs with labels zero]]", "[[Squared loss]]", "[[One example per step drawn with fixed probabilities]]", "[[Curvature at the start above the stability threshold and below twice it]]", "[[Infinite-width limit]]"]
about: ["[[Catapult mechanism]]", "[[Loss spikes and training instability]]"]
shows: ["[[Loss spike]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Train the [[Two-layer linear network (definition)|two-layer linear network]] of width $m$ on [[Scalar inputs with labels zero|scalar inputs with labels zero]], with the loss $\frac12f(x_i;\theta)^2$, by SGD on [[One example per step drawn with fixed probabilities|one example per step]]. Write $f_t=f(1;\theta_t)$ for the output at the input 1, and let $\kappa_t=\frac1m\sum_{q=1}^m(a_q^2+w_q^2)$ be the curvature, which is the tangent kernel at that input. Let $s_i=x_i^2$, and suppose that $2<\eta\kappa_0\max_is_i<4$. Define

$$G(\kappa)=\sum_{i=1}^n\nu_i\log\bigl\lvert1-\eta\kappa s_i\bigr\rvert,\qquad \vartheta(\kappa)=\sup\Bigl\{\beta\ge0:\ \sum_{i=1}^n\nu_i\bigl\lvert1-\eta\kappa s_i\bigr\rvert^{\beta}\le1\Bigr\}.$$

- If $G(\kappa_0)>0$, then, as $m/\eta\to\infty$, $f_t^2$ reaches with high probability any level that is large compared with $f_0^2$ and at most of the order $m/(\eta\log^2(m/\eta))$. The spike then lowers the curvature to at most some value $\kappa_\star<\kappa_0$.
- If $G(\kappa_0)<0$, then the probability that $f_t^2$ reaches a level $M$, between $f_0^2$ and the order of $m/\eta$ up to a power of its logarithm, is $(f_0^2/M)^{\vartheta(\kappa_0)/2+o(1)}$, with $\vartheta(\kappa_0)>0$, where $o(1)$ goes to zero as $M/f_0^2\to\infty$.

```quote
[Inflationary Case] If $G(\lambda_{0})>0$, then, with high probability over the dynamics, the loss $|\mu(t)|^{2}$ reaches any threshold [...] The spike then produces a reduction in the kernel $\lambda$ reducing it to at most some explicit $\lambda_{\star}\in(0,\lambda_{0})$
```

> [!notation]
> - $\kappa_t$ — the curvature after $t$ steps: the tangent kernel at the input 1, the mean over the units of $a_q^2+w_q^2$.
> - $s_i$ — the square of the input $x_i$.
> - $G$ — the mean, over the example that is drawn, of the logarithm of the factor by which a step multiplies a small output.
> - $\vartheta$ — the exponent of the probability of a spike.
> - $M$ — a level of the squared output.
> - $\beta$ — an exponent over which the supremum is taken.

## Proof

In the source, Sections 3 to 5. While the output is small, a step multiplies it by $1-\eta\kappa s_i$ and leaves the curvature nearly unchanged, so the logarithm of the output is a random walk with the mean step $G$. The law of large numbers gives the first case. In the second, the power $\vartheta$ of the output is a martingale, which gives the probability that the walk climbs to a given level. The work is in the changes of the curvature on the way.

## Remarks

- The source writes the width as `n`, the squares as `s_i^2`, the curvature as `λ`, the output as `μ` and the probabilities as `p_i`. Its theorem says "with high probability" and gives the rates in the theorems of its Sections 3 to 5.
- The source also gives a lower bound on the probability that a spike lowers the curvature by a given amount in the second case. It does not give the law of the curvature that training ends with in either case.
- Below the range, with $\eta\kappa_0\max_is_i<2$, every step shrinks the output and no spike is possible.
