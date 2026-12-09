---
type: result
summary: Under gradient flow on a deep matrix factorization, each singular value of the product matrix evolves with a rate that grows with its size, so the dynamics favour few large singular values, more strongly the deeper the factorization.
rigor: proved
kind: theorem
provenance: published
source: "[[arora2019implicit]]"
locator: "Theorem 3 and Section 3.1"
assumes: ["[[Deep matrix factorization]]", "[[Balanced initialization of a deep matrix factorization]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, objective, regime]
shows: ["[[Low-rank bias]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

Consider [[gradient flow (definition)|gradient flow]] on a [[deep matrix factorization]] of depth $N$ with [[balanced initialization of a deep matrix factorization|balanced initialization]], minimizing a general analytic loss $\ell$. Let $\sigma_1(t) \ge \sigma_2(t) \ge \cdots$ be the signed singular values of the product matrix $\Pi(t)$ at time $t$, with left and right singular vectors $u_j(t)$ and $\nu_j(t)$. Then each singular value evolves by

$$\dot{\sigma}_j(t) = -N \cdot \bigl(\sigma_j^2(t)\bigr)^{1-1/N} \cdot \bigl\langle \nabla \ell(\Pi(t)), \, u_j(t) \nu_j^\top(t) \bigr\rangle , \qquad j = 1, \ldots, \min(d, d') .$$

The factor $(\sigma_j^2)^{1-1/N}$ makes the rate of change of a singular value grow with its size: small singular values progress very slowly and large ones rapidly, and the effect sharpens with the depth $N$. The source reads this as an implicit regularization towards low rank that intensifies with depth: the dynamics promote solutions with a few large singular values and many small ones.

> [!notation]
> - $\Pi(t)$ — the product of the factor matrices at time $t$; the source writes it `W(t)`.
> - $u_j(t)$ — the $j$-th left singular vector of $\Pi(t)$ at time $t$.
> - $\nu_j(t)$ — the $j$-th right singular vector of $\Pi(t)$ at time $t$.

```quote
The signed singular values of the product matrix $W(t)$ evolve by: [...] If the matrix factorization is non-degenerate, i.e. has depth $N\geq 2$, the singular values need not be signed (we may assume $\sigma_{r}(t)\geq 0$ for all $t$). [...] Overall, the dynamics promote solutions that have a few large singular values and many small ones, with a gap that is more extreme the deeper the matrix factorization is. This is an implicit regularization towards low rank, which intensifies with depth.
```

## Proof

In the source, Appendix B.4: Lemma 1 gives the dynamics of the product matrix under balanced initialization, and the singular value decomposition of that equation yields the evolution of each signed singular value.

## Remarks

- The theorem describes the dynamics of the singular values of the product matrix; it is not a statement that the trained matrix has low rank. The low-rank reading is the source's interpretation in Section 3.1, supported by experiments with small learning rate and near-zero initialization (Figure 13 of [[arora2019implicit]]), the regime of [[Small random initialization with gradient flow]].
- The source writes the product matrix as `W(t)` and the singular values as `\sigma_r(t)`; this wiki writes the product $\Pi(t)$ and its singular values $\sigma_j(t)$, with the index $j$ a generic index as in [[General mathematical notation]].
- The balancedness condition is the matrix-factorization case of [[Approximate balancedness]] at zero tolerance.
