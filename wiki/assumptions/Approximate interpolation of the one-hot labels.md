---
type: assumption
summary: The last-layer output matrix is within epsilon 1 of the one-hot label matrix in Frobenius norm.
axis: trajectory
source: "[[jacot2024wide]]"
locator: "Theorem 3.1"
review: draft
---

The output $Z_L$ of the last layer of the network approximately interpolates the one-hot label matrix $Y$: for a tolerance $\varepsilon_1>0$,

$$\lVert Z_L - Y\rVert_{\mathrm{F}} \le \varepsilon_1 .$$

```quote
At this point, we state our result giving a set of sufficient conditions for NC1, NC2 and NC3.

#### Theorem 3.1 .

If the network satisfies

- •

approximate interpolation, i.e., $\left\|Z_{L}-Y\right\|_{F}\leq\epsilon_{1}$,
```

> [!notation]
> - $Z_L$ — the output matrix of the last layer, with one column per training example.
> - $Y$ — the matrix of one-hot class labels.
> - $\varepsilon_1$ — the tolerance of approximate interpolation.
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert\cdot\rVert_{\mathrm{F}}$.

## Remarks

- This is the first of the three conditions in [[jacot2024wide]]'s Theorem 3.1; Theorem 4.4 of the same paper proves that gradient descent reaches it.
