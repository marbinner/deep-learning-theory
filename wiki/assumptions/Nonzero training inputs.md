---
type: assumption
summary: Every training input has nonzero Euclidean norm, so the minimum training-input norm is positive.
axis: data
source: "[[miyagawa2026symmetry]]"
locator: "Section 4 and Theorem 4.1"
review: draft
---

Let $\rho$ be the minimum Euclidean norm of the training inputs,

$$\rho := \min_{1 \le i \le n} \lVert x_i \rVert_2.$$

The assumption is $\rho \neq 0$, so every training input has nonzero Euclidean norm and $\rho > 0$.

> [!notation]
> - $\rho$ — the minimum Euclidean norm of the training inputs.

```quote
Let $\Lambda_{\star}:=\|W_{1,\star}\|_{\mathrm{op}}$, where $W_{1,\star}$ is the first-layer block of $s([\theta_{\star}])$, and define
$\rho:=\min_{1\leq i\leq n}\|x_{i}\|_{2}.$
Then quotient flatness implies input smoothness:

#### Theorem 4.1 (Quotient flatness implies input smoothness)

Assume $\rho\neq 0$. Let $[\theta_{\star}]\in\mathcal{M}$ be an interpolation solution. Then,
```

## Remarks

- The source says that $\rho > 0$ is needed to divide by $\lVert x_i \rVert_2$ uniformly; if a training input vanished, the bound would degenerate, which it says can be avoided without loss of generality by redefining the range of $x$ (Section 4).
