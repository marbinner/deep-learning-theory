---
type: assumption
summary: "At a local minimum the Hessian has a few nonzero outlier eigenvalues and all remaining eigenvalues are vanishingly small."
axis: objective
source: "[[mori2022power]]"
locator: "Section 4, Assumption 4.5"
review: draft
---

At a local minimum $\theta^\star$, the eigenvalue spectrum of the Hessian $H(\theta^\star)$ has $n_{\mathrm{eff}}$ nonzero eigenvalues, called outliers, and the remaining $p-n_{\mathrm{eff}}$ eigenvalues are vanishingly small.

```quote
#### Assumption 4.5 (Hessian outliers) .

The eigenvalue spectrum of the Hessian $H(\theta^{*})$ at $\theta^{*}$ has $n$ nonzero eigenvalues, which are called “outliers”.
The remaining $P-n$ eigenvalues are vanishingly small.
```

> [!notation]
> - $n_{\mathrm{eff}}$ — the number of nonzero outlier eigenvalues of the Hessian at the minimum, called the effective dimension; the source writes it `$n$`.

## Remarks

- The symbol $n$ is reserved in the wiki for the number of training examples, so the source's effective dimension is written $n_{\mathrm{eff}}$ here.
- The source cites empirical work that the Hessian spectrum has a small number of large outliers and that the remaining directions are nearly flat (Section 4).
