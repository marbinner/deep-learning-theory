---
type: assumption
summary: The link of the multi-index target grows at most polynomially in the norm of its argument.
axis: target
source: "[[arnaboldi2024repetita]]"
locator: "Assumption 1"
models: ["[[Multi-index models]]"]
review: draft
---

The link $g$ of the [[Multi-index model (definition)|multi-index target]] has at most polynomial growth: there is a constant $C>0$ such that for every vector $u \in \mathbb{R}^r$ of $r$ real coordinates,

$$\lvert g(u) \rvert \le C (1 + \lVert u \rVert)^C .$$

```quote
The functions $\sigma$ and $h^{\star}$ have at most polynomial growth, in the sense that there exists a constant $C>0$ such that for all $x\in\mathbb{R},\mathbf{x}\in\mathbb{R}^{k}$,

$$|\sigma(x)|\leq C(1+|x|)^{C}\quad\text{and}\quad|h^{\star}(\mathbf{x})|\leq C(1+\|\mathbf{x}\|)^{C}.$$

(3)
```

> [!notation]
> - $g$ — the link function of the target, written `h^*` in the source.
> - $u$ — the vector of $r$ index coordinates on which the link is evaluated.
> - $C$ — the constant of the polynomial growth bound, the same in the exponent as in the prefactor in the source's condition.

## Remarks

- The source writes the link as `h^*` and its input as `\mathbf{x}`; this note writes $g$ and $u$, as the wiki's [[Multi-index model (definition)]] does. The source also assumes the same polynomial growth for the activation; that half is recorded in [[Polynomially bounded measurable activation]].
- The condition ensures that all Gaussian moments appearing in the analysis exist. It allows the polynomial links of [[Polynomial single-index link]] and many non-polynomial links.
