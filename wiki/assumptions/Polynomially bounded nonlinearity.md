---
type: assumption
summary: A function that grows at most like a power of the norm of its argument, which covers an activation and its derivative.
axis: architecture
source: "[[yang2020tensor]]"
locator: "Theorem 7.2, footnote 9"
review: draft
---

A function $\varphi:\mathbb{R}^{r}\to\mathbb{R}$ is **polynomially bounded** when $|\varphi(x)| \le C\lVert x\rVert^{q} + c$ for some constants $q, C, c > 0$ and every $x$. The source asks this of the nonlinearities of the program, which include the derivative of the activation in the backward pass.

```quote
We say a function $\phi:\mathbb{R}^{k}\to\mathbb{R}$ is polynomially-bounded if $|\phi(x)|\leq C\|x\|^{p}+c$ for some $p,C,c>0$, for all $x\in\mathbb{R}^{k}$.
```

> [!notation]
> - $r$ — the number of arguments of the function; the source writes `k`, which is an index throughout the wiki.
> - $q$ — the exponent of the norm in the bound; the source writes `p`, which is the number of parameters throughout the wiki.
> - $C$, $c$ — the positive constants in the bound.

## Remarks

- The condition is weaker than [[Controlled nonlinearity]]: a polynomially bounded function is controlled, and a controlled function need not be polynomially bounded.
- The source requires that the nonlinearities of the program, which include the derivative of the activation in the backward pass, have polynomially bounded weak derivatives (Corollary 7.3).
