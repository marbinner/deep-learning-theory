---
type: definition
kind: property
axis: algorithm
summary: An optimization algorithm whose iterates stay within a ball around the start that grows at most exponentially with the number of steps.
source: "[[mishchenko2023prodigy]]"
locator: "Definition 1"
review: draft
---

An optimization algorithm is **exponentially bounded** if there is a constant $c > 0$ such that, for every sequence of gradients bounded in norm by $G$, the iterates it returns from $\theta_0$ satisfy

$$\lVert \theta_t - \theta_0 \rVert \le 2^t c$$

at every step $t$.

```quote
An optimization algorithm is exponentially bounded if there exists a constant $d_{0}$, so that for any sequence of G-bounded gradients it returns a sequence of iterates such that for all $k$:

$$\left\|x_{k}-x_{0}\right\|\leq 2^{k}d_{0}.$$
```

> [!notation]
> - $c$ — the constant that sets the scale of the iterates of an exponentially bounded algorithm.
> - $G$ — the Lipschitz constant of the objective: the bound on the norm of its subgradients.

## Remarks

- The source writes the constant `d_0`; the wiki writes $c$, because the wiki uses that letter for the initial bound on the distance to the solution in [[D-Adaptation]].
- The source shows that D-Adaptation, Prodigy and DoG are exponentially bounded (Theorem 3). The property rules out methods whose iterates can jump by an unbounded factor in one step, which is what a method would need in order to find the scale of the problem faster than a logarithm.
