---
type: assumption
summary: The network is the average of units that apply one smooth activation to a linear function of the input, only the input weights are trained, and the derivatives of the activation up to the third are controlled.
axis: architecture
source: "[[glasgow2026uniform]]"
locator: "Section 2.1; Section 2.3, Assumption Regularity (i)"
models: ["[[Two-layer network]]"]
review: draft
---

The network with $m$ neurons is

$$f(x)=\frac1m\sum_{j=1}^m\varphi(w_j^\top x),$$

and training moves the weight vectors $w_j$ only. The vectors are either free in $\mathbb{R}^d$ or kept on the unit sphere $\mathbb{S}^{d-1}$ by projecting the gradient. There is a constant $C_{\mathrm{reg}}$ for which the activation $\varphi$ and its first three derivatives $\varphi'$, $\varphi''$, $\varphi'''$ meet one of two conditions.

- For free vectors: $\varphi$, $\varphi'$ and $\varphi''$ have total variation at most $C_{\mathrm{reg}}$, and $|\varphi(0)|$, $|\varphi'(0)|$, $|\varphi''(0)|$ and $\sup|\varphi'''|$ are at most $C_{\mathrm{reg}}$.
- For vectors on the sphere: the fourth moments of $\varphi$ and of its first three derivatives at a sub-Gaussian argument are at most $C_{\mathrm{reg}}^4$.

> [!notation]
> - $C_{\mathrm{reg}}$ — the regularity constant of the source, which bounds the activation, the data and the initial weights.

```quote
If $\mathcal{S}=\mathbb{R}^{d}$: $\sigma,\sigma^{\prime}$ and $\sigma^{\prime\prime}$ have total variation at most $C_{\text{reg}}$. Also, $|\sigma(0)|,|\sigma^{\prime}(0)|,|\sigma^{\prime\prime}(0)|,|\sigma^{\prime\prime\prime}|_{\infty}\leq C_{\text{reg}}$.
```

## Remarks

- The ReLU is excluded. When the network is trained on the whole data distribution, the bound on the total variation can be dropped, and a smoothed ReLU is then allowed (footnote 2 and Section 2.3 of the source).
- The source believes that its theorem also holds when output weights are trained, and says that it has not verified all the details (Remark 5).
