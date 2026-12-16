---
type: assumption
summary: The nonlinearity of a mean-field GNN is Lipschitz and bounded in infinity norm, its aggregation and transformed-neighbor maps are Lipschitz, and its weight matrices have bounded spectral norms.
axis: architecture
source: "[[garg2020generalization]]"
locator: "Section 5, Eq. (2)"
review: draft
---

In the update of [[Mean-field message-passing GNN]], the maps $\varphi$, $\rho$ and $g$ are Lipschitz with constants $C_\varphi$, $C_\rho$ and $C_g$ respectively; the nonlinearity satisfies $\lVert\varphi(x)\rVert_\infty\le M_\varphi<\infty$ for all $x$ and $\varphi(0)=0$; the aggregation map and transformed-neighbor map satisfy $\rho(0)=0$ and $g(0)=0$; and the two weight matrices satisfy $\lVert W_1\rVert_2\le U_1$ and $\lVert W_2\rVert_2\le U_2$.

```quote
We assume $\rho(0)=0$, $||x_{v}||_{2}\leq B_{x}$ for all $v$, $||\phi(x)||_{\infty}\leq b<\infty$ for all $x\in\mathbb{R}^{r}$, $\phi(0)=0$, $g(0)=0$. One possible choice of $\phi$ is a squashing function such as tanh. We also assume that $\phi$, $\rho$, and $g$ have Lipschitz constants $C_{\phi}$, $C_{\rho}$, and $C_{g}$ respectively; and that $W_{1}$ and $W_{2}$ have bounded norms: $||W_{1}||_{2}\leq B_{1}$, $||W_{2}||_{2}\leq B_{2}$.
The weights $W_{1},W_{2}$ and functions $\phi,\rho,g$ are shared across nodes and layers.
```

> [!notation]
> - $C_\varphi$ — the Lipschitz constant of the nonlinearity $\varphi$; $C_\rho$ and $C_g$ are the Lipschitz constants of the aggregation map $\rho$ and the transformed-neighbor map $g$. The source writes the first as `$C_{\phi}$`.
> - $M_\varphi$ — the bound on the infinity norm of the nonlinearity $\varphi(x)$; the source writes it `$b$`.
> - $U_1$, $U_2$ — the bounds on the spectral norms of $W_1$ and $W_2$; the source writes them `$B_{1}$` and `$B_{2}$`.

## Remarks

The bounds $U_1$ and $U_2$ may be taken as the learned spectral norms of the two weight matrices, since the source notes that they are not fixed in advance. The source assumes $\rho(0)=0$ and $g(0)=0$ together with $\varphi(0)=0$, keeping all three maps anchored at the origin. Only the nonlinearity has an infinity-norm bound in the source; the aggregation and transformed-neighbor maps are assumed Lipschitz but not bounded.
