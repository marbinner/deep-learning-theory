---
type: assumption
summary: The ridge penalty is larger than minus a fixed fraction of the total variance in the tail.
axis: objective
source: "[[tsigler2022benign]]"
locator: "Section 4, Assumption NoncritReg"
uses: ["[[Effective rank of a covariance]]"]
review: draft
---

For a split after $k$ eigendirections, there is a constant $\tau \in [0, 1)$ such that the ridge penalty $\lambda$ satisfies

$$\lambda > -\tau \sum_{i>k}\nu_i,$$

where $\nu_i$ are the eigenvalues of the covariance.

```quote
Our arguments, however, only support this intuition when the following technical assumption holds for some constant $\gamma<1$:

- NoncritReg($k,\gamma$)

Assume that $\lambda>-\gamma\sum_{i>k}\lambda_{i}$.
```

> [!notation]
> - $\tau$ — a constant in $[0,1)$ that bounds how negative the penalty may be.

## Remarks

The source writes `\gamma` for the constant this note calls $\tau$. The condition keeps the expected value of the tail Gram matrix positive definite; it allows $\lambda = 0$ and a range of negative penalties. It is Assumption NoncritReg of [[tsigler2022benign]], Section 4.
