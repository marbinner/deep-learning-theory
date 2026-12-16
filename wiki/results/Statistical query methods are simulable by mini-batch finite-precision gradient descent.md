---
type: result
summary: "Every statistical query method with k queries and tolerance tau is simulated by mini-batch gradient descent with precision tau over sixteen and a number of steps inverse in the batch size and squared tolerance."
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2021power]]"
locator: "Theorem 1d"
assumes: ["[[Finite-precision mini-batch stochastic gradient descent]]", "[[Statistical query algorithm (definition)]]", "[[Squared loss for finite-precision gradient descent]]", "[[Binary input vectors and binary labels]]"]
independent-of: [architecture, initialization, regime]
about: ["[[Finite precision and statistical query bounds]]"]
review: draft
---

Let $C$ be the constant of the theorem and let $\delta>0$. For any batch size $B$ and any [[Statistical query algorithm (definition)|statistical query algorithm]] making $k$ queries of tolerance $\tau>0$, there is a [[Finite-precision mini-batch stochastic gradient descent]] method with precision $\rho=\tau/16$, batch size $B$,

$$T'=k\left\lceil\frac{C\log(k/\delta)}{B\tau^{2}}\right\rceil$$

steps, polynomially many parameters, and the same randomization whose expected risk is at most that of the statistical query algorithm plus $\delta$ for every source distribution $\mathcal{D}$ over $\{0,1\}^d\times\{0,1\}$.

```quote
There exists a constant $C$ such that for all $\delta>0$,
for all $b$ and all $k,\tau,r$, it holds that

$${\mathsf{bSGD}}(T^{\prime},{\bm{\rho}=\frac{\tau}{16}},{\bm{b}},p^{\prime}=r+2T,r^{\prime}=r)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{SQ}}(k,\tau,r)\,.$$

where $T^{\prime}=k\cdot\left\lceil\frac{C\log(k/\delta)}{b\tau^{2}}\right\rceil$.
```

> [!notation]
> - $C$ — a constant independent of the other parameters of the theorem.
> - $\delta$ — the additive error allowed in the risk of the simulated method.
> - $T'$ — the number of gradient steps of the simulating method.

## Remarks

- The source writes the batch size as `b`; this note writes $B$.
- The source also gives a neural-network version with a piecewise-linear activation, with polynomially many parameters (Theorem 1d).
- The precision is set to $\rho=\tau/16$, while the number of steps grows with $1/(B\tau^2)$: a larger batch or coarser statistical query tolerance needs fewer steps. This holds for every batch size, without a sample-size condition; the reverse direction at coarse precision is [[Finite-precision mini-batch gradient descent is simulable by statistical queries|Theorem 1c]].
