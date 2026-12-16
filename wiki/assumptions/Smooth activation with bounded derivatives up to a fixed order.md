---
type: assumption
summary: "The activation is smooth and its derivatives up to a fixed finite order are uniformly bounded."
axis: architecture
source: "[[huang2020dynamics]]"
locator: "Assumption 2.1"
review: draft
---

For a fixed integer $\chi \ge 1$, the activation $\varphi$ of the network is smooth, and there is a constant $c > 0$ such that for every $1 \le s \le 2\chi+1$,

$$\lVert \varphi^{(s)} \rVert_\infty \le c .$$

```quote
The activation function $\sigma$ is smooth, and for any $1\leqslant r\leqslant 2p+1$, there exists a constant ${\mathtt{C}}_{r}>0$ such that the $r$-th derivative of $\sigma$ satisfies
$\|\sigma^{(r)}(x)\|_{\infty}\leqslant{\mathtt{C}}_{r}.$
```

> [!notation]
> - $\chi$ — the truncation order of the neural tangent hierarchy.
> - $s$ — the order of the derivative of the activation.
> - $c$ — the uniform bound on the derivatives up to order $2\chi+1$.

## Remarks

- The source notes that sigmoid, hyperbolic tangent and softplus satisfy this condition, and that softplus approximates ReLU as its parameter grows.
- The source writes `\sigma` for the activation and `p` for the truncation order; this wiki writes $\varphi$ for the activation and $\chi$ for the order because $p$ is the number of parameters.
