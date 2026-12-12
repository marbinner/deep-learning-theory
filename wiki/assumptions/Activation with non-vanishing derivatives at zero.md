---
type: assumption
summary: The activation is differentiable enough, and each of its derivatives at zero up to the degree of the target is non-zero.
axis: architecture
source: "[[abbe2022merged]]"
locator: "Theorem 10"
review: draft
---

The activation $\varphi$ is $2^{P-1}+1$ times differentiable, and its derivatives at zero of every order up to $P$ are non-zero:

$$\varphi^{(k)}(0) \ne 0, \qquad k = 0, 1, \dots, P .$$

In the result that assumes this condition the target is a vanilla staircase with one monomial of every degree from $1$ to $P$, so $P$ is also the degree of the target.

```quote
Let $h_{*}$ be of the form $h_{*}({\bm{z}})=\alpha_{1}z_{1}+\alpha_{2}z_{1}z_{2}+\ldots+\alpha_{P}z_{1}z_{2}\cdots z_{P}$ where $\alpha_{i}\neq 0$ for $i\in[P]$. Then $h_{*}$ is strongly $O(d)$-SGD-learnable using any activation function $\sigma\in{\mathcal{C}}^{2^{P-1}+1}(\mathbb{R})$ with nonzero derivatives $\sigma^{(r)}(0)\neq 0$ for $r=0,\ldots,P$.
```

> [!notation]
> - $P$ — the number of relevant Boolean coordinates of the target. Here $P$ counts coordinates, not parameters.

## Remarks

- The condition is on the activation alone and does not involve the dimension: a smooth activation whose Taylor expansion at zero has a non-zero coefficient at every degree up to $P$ satisfies it. Examples are a shifted logistic sigmoid whose value and derivatives at zero are non-zero, and a polynomial whose coefficients of every degree up to $P$ are non-zero.
- A polynomial activation of degree below $P$ fails it, because its derivative of order $P$ at zero is zero. The source's other sufficiency theorem, for a general merged staircase, instead uses the single activation $(1+x)^L$ with $L = 2^{8P}$ (Theorem 9).
- The source uses `P` for both the number of relevant coordinates and the degree of the vanilla staircase, which coincide there because the staircase has one monomial of each degree from $1$ to $P$. This note keeps that use of $P$.