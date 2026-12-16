---
type: assumption
aliases: [CondNum]
summary: With high probability the Gram matrix of the data tail, shifted by the ridge penalty, is positive definite with a bounded condition number.
axis: [data, objective]
source: "[[tsigler2022benign]]"
locator: "Section 4, Assumption CondNum"
review: draft
---

For a split after $k$ eigendirections, there are a failure probability $\Delta \in (0,1)$ and a bound $\kappa \ge 1$ such that, with probability at least $1 - \Delta$, the matrix

$$A_k = X_{k:\infty} X_{k:\infty}^\top + \lambda I_n$$

is positive definite and has condition number at most $\kappa$.

```quote
- CondNum($k,\delta,L$)

Assume that with probability at least $1-\delta$ the matrix $A_{k}$ is positive-definite (PD) with condition number at most $L$.
```

> [!notation]
> - $A_k$ — the Gram matrix of the last $p-k$ columns of the data, shifted by the ridge penalty.
> - $\kappa$ — the bound on the condition number.
> - $\Delta$ — the failure probability.

## Remarks

This is Assumption CondNum of [[tsigler2022benign]], Section 4, with the source's `L` written $\kappa$, because $L$ is the depth in this wiki. The assumption is the general condition on the spectrum of $A_k$ under which the authors' bounds are sharp; Section 5 of the source gives sufficient conditions in terms of the effective rank and a small-ball property of the tail: under [[Noncritical ridge regularization]], for sub-Gaussian data, if the effective rank of the tail is large and the regularized squared norm of the tail of a data vector exceeds a constant fraction of its expectation with probability at least $(1-\Delta)^{1/n}$, then $A_k$ has condition number at most $\kappa$ with probability at least $1-\Delta$ minus an exponentially small term.
