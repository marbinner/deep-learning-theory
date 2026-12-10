---
type: result
summary: With light-tailed data, one-pass minibatch SGD on linear regression has a unique stationary distribution whose tail is a power law, and the iterates converge to it in distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[gurbuzbalaban2021heavy]]"
locator: "Theorem 2"
assumes: ["[[Linear regression (definition)]]", "[[One pass over the data in minibatches]]", "[[Data with finite moments of every order]]"]
independent-of: ["initialization", "regime"]
shows: ["[[Heavy-tailed distribution]]"]
quantity: ["[[Tail index]]"]
models: ["[[Linear regression]]"]
about: ["[[Heavy-tailed gradient noise]]"]
review: draft
---

Let the data meet [[Data with finite moments of every order]], and train [[Linear regression (definition)|linear regression]] with $p = d$ covariates by [[One pass over the data in minibatches|one pass over the data in minibatches]] of size $B$, with learning rate $\eta > 0$. Write $G_t$ for the set of examples of step $t$, and

$$M_t = I - \frac{\eta}{B}\sum_{i \in G_t} x_i x_i^\top , \qquad q_t = \frac{\eta}{B}\sum_{i \in G_t} y_i x_i ,$$

so that the parameters follow $\theta_t = M_t \theta_{t-1} + q_t$. Let

$$h(s) = \lim_{k \to \infty} \left( \mathbb{E} \lVert M_k M_{k-1} \cdots M_1 \rVert^{s} \right)^{1/k}$$

and let $\rho$ be the top Lyapunov exponent of the recursion, the limit of $\frac{1}{2k}\log \lambda_{\max}\bigl((M_k \cdots M_1)^\top (M_k \cdots M_1)\bigr)$ as $k \to \infty$. If $\rho < 0$ and there is a unique $\alpha > 0$ with $h(\alpha) = 1$, then the recursion has a unique stationary distribution $\theta_\infty$, the iterates converge to it in distribution, and there is a positive continuous function $e_\alpha$ on the unit sphere such that for every unit vector $u$

$$\lim_{t \to \infty} t^{\alpha}\, \mathbb{P}\left( u^\top \theta_\infty > t \right) = e_\alpha(u) .$$

In particular the tail index of $\theta_\infty$ is $\alpha$, and it is below two when $h(2) > 1$, so that the stationary distribution has infinite variance.

```quote
Consider the SGD iterations (3.5). If $\rho<0$ and there exists a unique positive $\alpha$ such that $h(\alpha)=1$, then (3.5) admits a unique stationary solution $x_{\infty}$ and the SGD iterations converge to $x_{\infty}$ in distribution, where the distribution of $x_{\infty}$ satisfies $\lim\nolimits_{t\to\infty}t^{\alpha}\mathbb{P}\left(u^{T}x_{\infty}>t\right)=e_{\alpha}(u)\,,\quad u\in\mathbb{S}^{d-1}\,,$ for some positive and continuous function $e_{\alpha}$ on $\mathbb{S}^{d-1}$.
```

> [!notation]
> - $M_t$ — the multiplicative term of the recursion at step $t$.
> - $q_t$ — the additive term of the recursion at step $t$.
> - $G_t$ — the set of indices of the examples in the minibatch of step $t$.
> - $h$ — the growth rate of the moment of order $s$ of a product of the matrices $M_t$.
> - $s$ — the order of the moment in the growth function.
> - $\rho$ — the top Lyapunov exponent of the recursion.
> - $e_\alpha$ — the function that the limit of the tail probability gives on the unit sphere.
> - $\alpha$ — the tail index.
> - $u$ — a unit vector, the direction of a projection.

## Proof

In the source, Appendix C.1. The recursion is a linear random recurrence with a negative top Lyapunov exponent, and the proof applies Theorem 4.4.15 of Buraczewski et al. (2016), which goes back to Alsmeyer and Mentemeier (2012) and Kesten (1973), after checking its six conditions: the matrix is invertible with probability one, it has a continuous density near the identity, the Lyapunov exponent is negative and the growth function crosses one at $\alpha$, the recursion has no fixed point, the moment of order $\alpha$ of the matrix and of its inverse with the logarithmic factors is finite, and the moment of order $\alpha$ of the additive term is positive and finite.

## Remarks

- The source writes `d` for the number of parameters and `b` for the batch size, and `x_k` for the parameters; here they are $p$, $B$ and $\theta_t$. Its objective is half the expected squared error, which differs from the sum of squares in [[Linear regression (definition)]] by a constant factor and leaves the recursion unchanged up to the scale of the learning rate.
- The theorem is asymptotic in the number of steps at a fixed batch size, dimension and learning rate; it says nothing about a finite run.
- The growth function is convex with $h(0) = 1$ and decreasing at zero when the Lyapunov exponent is negative, so the tail index is smaller than two exactly when $h(2) > 1$; the source states the equivalent form with the critical learning rate in Proposition 5.
