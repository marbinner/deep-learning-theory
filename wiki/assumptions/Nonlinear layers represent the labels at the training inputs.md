---
type: assumption
summary: The nonlinear layers can map the training inputs exactly to the one-hot labels with parameters of squared norm c.
axis: [architecture, data]
source: "[[jacot2024wide]]"
locator: "Theorem 5.2"
review: draft
---

There are parameters of the nonlinear layers whose output on the training inputs equals the one-hot label matrix and whose squared Euclidean norm is a constant $c$: writing $\theta_{\mathrm{nl}}$ for those parameters,

$$Z_{L_1}(\theta_{\mathrm{nl}}) = Y, \qquad \lVert\theta_{\mathrm{nl}}\rVert^2 = c.$$

```quote
#### Theorem 5.2 .

Let $\sigma$ satisfy Assumption 4.2. Assume there exist parameters of the nonlinear part $\theta_{nonlin}=(W_{\ell})_{\ell=1}^{L_{1}}$ such that $Z_{L_{1}}=Y$ and $\|\theta_{nonlin}\|_{2}^{2}=c$.
```

> [!notation]
> - $\theta_{\mathrm{nl}}$ — the parameters of the nonlinear layers.
> - $Z_l$ — the output matrix of layer $l$.
> - $L_1$ — the number of nonlinear layers.
> - $Y$ — the matrix of one-hot class labels.
> - $c$ — the squared norm of the parameters of the nonlinear part.

## Remarks

- The source writes the nonlinear parameters as `\theta_{nonlin}`; this note writes $\theta_{\mathrm{nl}}$.
- The source notes that this condition is guaranteed for large enough width by approximation theorems or by convergence results, and it is also obtained in the limit $\lambda\to0$ in its Proposition 4.5.
