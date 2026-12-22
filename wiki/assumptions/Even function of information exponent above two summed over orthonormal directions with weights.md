---
type: assumption
summary: "The label is a weighted sum of one even function of the projections of the input on many orthonormal directions, without noise, and the function has no Hermite part of degree zero or two."
axis: target
source: "[[ren2025emergence]]"
locator: "Eq. (1) and Assumption 2.1, Section 2.1"
uses: ["[[Information exponent (definition)]]"]
models: ["[[Multi-index models]]"]
review: draft
---

The label is

$$f^\star(x) = \sum_{k=1}^{P} a_k^\star\, \varphi(x^\top w_k^\star)$$

for orthonormal directions $w_1^\star, \dots, w_P^\star \in \mathbb{R}^d$ and weights $a_1^\star \ge \dots \ge a_P^\star \ge 0$ whose squares add up to one. There is no label noise. The function $\varphi$ is the same for all directions, and for a standard normal $z$:

- $\varphi$ is even, $\mathbb{E}\,\varphi(z)^2 = 1$, and the lowest degree at which it has a nonzero Hermite coefficient is an even number $\kappa \ge 4$. This $\kappa$ is the [[Information exponent (definition)|information exponent]] of each part of the target.
- The coefficient $\hat\varphi_\kappa$ of that degree is at least a positive constant. The first two derivatives of $\varphi$ have a bounded second moment under $z$, and $\varphi$ and $\varphi'$ grow at most polynomially.

```quote
$\sigma$ is even and has information exponent $\mathrm{IE}(\sigma)=2I$ for $I>1$, that is, the Hermite expansion of $\sigma$ is given as $\sigma=\sum_{i=I}^{\infty}\hat{\sigma}_{2i}h_{2i}$, and we require $\hat{\sigma}_{2I}\geq c_{\sigma}$
```

> [!notation]
> - $P$ — the number of directions of the target. Here $P$ counts directions, not parameters.
> - $w_k^\star$ — the $k$-th direction of the target, a unit vector.
> - $a_k^\star$ — the weight of the $k$-th direction in the target.
> - $\kappa$ — the information exponent of the function that is applied to each direction, an even number of at least four.
> - $\hat\varphi_\kappa$ — the Hermite coefficient of $\varphi$ at degree $\kappa$.
> - $z$ — a standard normal variable: the projection of the input on a direction has this distribution.

## Remarks

- The fourth Hermite polynomial is the example that the source uses in its proof sketch. The square $z^2 - 1$ is excluded, and so is the absolute value, since both have a part of degree two.
- A part of degree two depends on all directions together through a quadratic form, and the directions then disturb each other during training. With $\kappa \ge 4$ each of them is learned almost as if it were alone. This is why the source makes the assumption.
- [[Orthogonal multi-index target]] and [[Scale-free sum of even ridge functions with a nonzero second Hermite coefficient]] are related conditions. The second one asks for the opposite, a part of degree two that does not vanish.
- The source writes the exponent as `2I`, the weights as `a_p` and the directions as `v_p^*`.
