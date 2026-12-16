---
type: assumption
summary: The Gram matrices of consecutive weight matrices in the linear head differ by at most epsilon 2 in operator norm.
axis: trajectory
source: "[[jacot2024wide]]"
locator: "Theorem 3.1"
review: draft
---

For a tolerance $\varepsilon_2>0$, every pair of consecutive linear layers in the linear head satisfies

$$\lVert W^{(l+1)\top} W^{(l+1)} - W^{(l)} W^{(l)\top}\rVert \le \varepsilon_2 \qquad \text{for } l = L_1+1, \dots, L-1,$$

where $L_1$ is the number of nonlinear layers and the norm of a matrix is its operator norm.

```quote
#### Theorem 3.1 .

If the network satisfies

- •

approximate interpolation, i.e., $\left\|Z_{L}-Y\right\|_{F}\leq\epsilon_{1}$,

- •

approximate balancedness, i.e., $\left\|W_{\ell+1}^{\top}W_{\ell+1}-W_{\ell}W_{\ell}^{\top}\right\|_{op}\leq\epsilon_{2}$, for $\ell\in\{L_{1}+1,\ldots,L-1\}$,
```

> [!notation]
> - $L_1$ — the number of nonlinear layers before the linear head.
> - $\varepsilon_2$ — the tolerance of approximate balancedness.

## Remarks

- The source writes layer weight matrices as `W_\ell` and the operator norm as `\| \cdot \|_{op}`; this wiki writes $W^{(l)}$ and uses the default matrix norm $\lVert\cdot\rVert$ for the operator norm.
- This is the second condition of Theorem 3.1 of [[jacot2024wide]]. Unlike [[Approximate balancedness]], it compares the operator norm of the Gram-matrix difference on the linear head along training, not the Frobenius norm of every layer at initialization.
