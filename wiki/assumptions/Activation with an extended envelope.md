---
type: assumption
summary: The activation grows at least linearly in absolute value on one side of zero and at most linearly everywhere, so that it reaches infinity on a half-line but no faster than linearly.
axis: architecture
source: "[[vladimirova2019understanding]]"
locator: "Definition 3.1"
review: draft
---

A nonlinearity $\varphi : \mathbb{R} \to \mathbb{R}$ has an extended envelope if there exist $c_1, c_2 \ge 0$ and $d_1, d_2 > 0$ such that

$$\lvert \varphi(u) \rvert \ge c_1 + d_1 \lvert u \rvert \quad \text{for all } u \in \mathbb{R}_+ \text{ or for all } u \in \mathbb{R}_-,$$

$$\lvert \varphi(u) \rvert \le c_2 + d_2 \lvert u \rvert \quad \text{for all } u \in \mathbb{R}.$$

The activation thus shoots to infinity at least linearly in one of the two directions, and at most linearly in both. ReLU, ELU, PReLU and SeLU meet it; a bounded activation such as the sigmoid or the tanh does not.

```quote
A nonlinearity $\phi:\mathbb{R}\to\mathbb{R}$ is said to obey the extended envelope property if there exist $c_{1},c_{2}\geq 0$, $d_{1},d_{2}>0$ such that the following inequalities hold

$\displaystyle|\phi(u)|$ $\displaystyle\geq c_{1}+d_{1}|u|\quad\text{for all }u\in\mathbb{R}_{+}\text{ or }u\in\mathbb{R}_{-},$

$\displaystyle|\phi(u)|$ $\displaystyle\leq c_{2}+d_{2}|u|\quad\text{for all }u\in\mathbb{R}.$
```

> [!notation]
> - $u$ — the argument of the activation.
> - $c_1$, $c_2$ — the constants of the lower and upper bounds of the extended envelope.
> - $d_1$, $d_2$ — the slopes of the lower and upper bounds of the extended envelope.

## Remarks

- This is [[Activation with a linear envelope]] with the lower bound added; the source calls the upper bound the extended envelope condition's second half and notes that compactly supported nonlinearities fail it while the majority of others, ReLU among them, meet it.
- The linear envelope alone is what stops an activation from inducing heavy-tail behaviour; the lower bound is what makes the growth of the tails with depth unavoidable rather than merely allowed.
