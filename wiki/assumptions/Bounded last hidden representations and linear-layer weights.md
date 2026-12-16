---
type: assumption
summary: The last two hidden feature matrices and every weight matrix of the linear head have operator norm at most r.
axis: trajectory
source: "[[jacot2024wide]]"
locator: "Theorem 3.1"
review: draft
---

For a constant $r>0$, the last two hidden feature matrices $Z_{L-2}$ and $Z_{L-1}$, and every weight matrix of the linear head, have operator norm at most $r$:

$$\lVert Z_{L-2}\rVert \le r, \quad \lVert Z_{L-1}\rVert \le r, \quad \lVert W^{(l)}\rVert \le r \quad \text{for } l = L_1+1, \dots, L .$$

```quote
#### Theorem 3.1 .

If the network satisfies

- •

approximate interpolation, i.e., $\left\|Z_{L}-Y\right\|_{F}\leq\epsilon_{1}$,

- •

approximate balancedness, i.e., $\left\|W_{\ell+1}^{\top}W_{\ell+1}-W_{\ell}W_{\ell}^{\top}\right\|_{op}\leq\epsilon_{2}$, for $\ell\in\{L_{1}+1,\ldots,L-1\}$,

- •

bounded representations and weights, i.e., $\left\|Z_{L-2}\right\|_{op},\left\|Z_{L-1}\right\|_{op},\left\|W_{\ell}\right\|_{op}\leq r$, for $\ell\in\{L_{1}+1,\ldots,L\}$,
```

> [!notation]
> - $Z_l$ — the output matrix of layer $l$.
> - $L_1$ — the number of nonlinear layers before the linear head.
> - $r$ — the bound on the operator norms.

## Remarks

- The source writes the layer outputs as `Z_\ell` and weight matrices as `W_\ell`; this note uses the wiki's $W^{(l)}$.
- This is the third condition of Theorem 3.1 of [[jacot2024wide]].
