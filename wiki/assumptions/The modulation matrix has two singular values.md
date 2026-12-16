---
type: assumption
summary: The fixed input modulation has only two distinct singular values, with a group of coordinates scaled by the larger one and the rest by the smaller one.
axis: data
source: "[[pezeshki2022multiscale]]"
locator: "Section 2.2, Assumption 1"
review: draft
---

The modulation matrix $F$ has two groups of singular values: the first $d_1$ are all equal to $\sigma_1$ and the remaining $d - d_1$ are all equal to $\sigma_2$, with condition number $\kappa = \sigma_1/\sigma_2 \ge 1$.

```quote
The modulation matrix, F, under a SVD, $\textsc{F}:=\textsc{U}\Sigma\textsc{V}^{T}$ has two sets of singular values such that the first $p$ singular values are equal to $\sigma_{1}$ and the remaining $d-p$ singular values are equal to $\sigma_{2}$. We let the condition number of F to be denoted by $\kappa:=\frac{\sigma_{1}}{\sigma_{2}}\geq 1$.
```

> [!notation]
> - $F$ — the fixed modulation matrix.
> - $d_1$ — the number of singular values of $F$ equal to $\sigma_1$; the source writes it $p$.
> - $\sigma_1$ — the larger singular value of the modulation matrix.
> - $\sigma_2$ — the smaller singular value of the modulation matrix.
> - $\kappa$ — the condition number of the modulation matrix, $\sigma_1/\sigma_2$.

## Remarks

- The source writes the number of larger singular values as `p`; this note writes $d_1$, since $p$ is the number of trainable parameters in the wiki's notation.
- $\sigma_1$ and $\sigma_2$ are singular values here, not standard deviations.
