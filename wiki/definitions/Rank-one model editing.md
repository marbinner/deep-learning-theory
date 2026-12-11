---
type: definition
kind: procedure
axis: algorithm
summary: Rank-one model editing inserts one key-value association into an MLP's projection matrix by the closed-form rank-one update that satisfies the new association while changing the stored memory as little as possible.
source: "[[meng2022locating]]"
locator: "Section 3.1 and Appendix A"
review: draft
---

**Rank-one model editing** (ROME) inserts one association into a linear associative memory $W$, the projection matrix of an MLP, which maps a stored key to the value associated with it. Given a new key $\kappa_\star$ and value $\nu_\star$, it sets

$$\hat W = W + \Lambda (C^{-1}\kappa_\star)^\top, \qquad \Lambda = \frac{\nu_\star - W\kappa_\star}{(C^{-1}\kappa_\star)^\top \kappa_\star},$$

where $C = UU^\top$ is the uncentered covariance of the stored keys, estimated from text, and $U$ is the matrix whose columns are those keys. The update satisfies $\hat W \kappa_\star = \nu_\star$ and is the solution of the constrained least-squares problem that minimizes the change to the stored key-value pairs.

```quote
We view $\smash{W^{(l)}_{proj}}$ as a linear associative memory (Kohonen, 1972; Anderson, 1972). This perspective observes that any linear operation $W$ can operate as a key–value store for a set of vector keys $K=[k_{1}\mid k_{2}\mid\dots]$ and corresponding vector values $V=[v_{1}\mid v_{2}\mid\dots]$, by solving $WK\approx V$, whose squared error is minimized using the Moore-Penrose pseudoinverse: $W=VK^{+}$.
Bau et al. (2020) observed that a new key–value pair $(k_{*},v_{*})$ can be inserted optimally into the memory by solving a constrained least-squares problem. In a convolutional network, Bau et al. solve this using an optimization, but in a fully-connected layer, we can derive a closed form solution:

$\displaystyle\text{minimize}\;\lVert\hat{W}K$
$\displaystyle-V\rVert\;\text{such that}\;\hat{W}k_{*}=v_{*}\quad\text{by setting}\;\hat{W}=W+\Lambda(C^{-1}k_{*})^{T}.$
```

> [!notation]
> - $U$ — the matrix whose columns are the keys already stored in a linear associative memory.
> - $\kappa_\star$ — the key of the association that is inserted.
> - $\nu_\star$ — the value of the association that is inserted.
> - $C$ — the uncentered covariance $UU^\top$ of the stored keys.
> - $\Lambda$ — the vector proportional to the residual of the new association on the old weights.

## Remarks

The source writes the stored keys as `K`, the new key as `k_*`, the new value as `v_*` and the projection matrix as `W^{(l)}_{proj}`; this note writes them $U$, $\kappa_\star$, $\nu_\star$ and $W$, because $K$ is the wiki's kernel symbol. The source estimates $C$ from a sample of Wikipedia text, and chooses $\kappa_\star$ as an average of the MLP activation after its nonlinearity over 50 random prefixes ending in the subject, and $\nu_\star$ by gradient descent on an objective that raises the probability of the new object and keeps the model's predictions about the subject's essence unchanged.
