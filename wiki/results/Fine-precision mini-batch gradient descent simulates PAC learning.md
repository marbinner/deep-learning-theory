---
type: result
summary: "If the gradient precision is finer than one over eight times the batch size, mini-batch gradient descent with fresh batches can simulate any sample-based learning method up to a small additive error."
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2021power]]"
locator: "Theorem 1a"
assumes: ["[[Finite-precision mini-batch stochastic gradient descent]]", "[[Fine gradient precision relative to batch size]]", "[[Squared loss for finite-precision gradient descent]]", "[[Binary input vectors and binary labels]]"]
independent-of: [architecture, initialization]
about: ["[[Finite precision and statistical query bounds]]"]
review: draft
---

Let $B$ be a batch size, let $\rho<1/(8B)$ be the gradient precision, and let $\delta>0$. For every learning method that takes $n$ examples and returns a predictor using $r$ random bits, there is a [[Finite-precision mini-batch stochastic gradient descent]] method with

$$T'=O(nd/\delta)$$

steps, batch size $B$, precision $\rho$, $p'=r+O(T'(d+\log B))$ parameters and $r'=r+O(T'\log B)$ random bits whose expected risk is at most that of the sample-based method plus $\delta$ for every source distribution $\mathcal{D}$ over $\{0,1\}^d\times\{0,1\}$.

```quote
For all $b$ and $\rho<1/(8b)$, and for all $m,r,\delta$,
it holds that

$${\mathsf{bSGD}}(T^{\prime}=O({mn}/{\delta}),{\bm{\rho}},{\bm{b}},p^{\prime}=r+O(T^{\prime}(n+\log b)),r^{\prime})\penalty\ \preceq_{\delta}\penalty\ {\mathsf{PAC}}(m,r)\,.$$

where $r^{\prime}=r+O(T^{\prime}\log b)$.
```

> [!notation]
> - $T'$ — the number of gradient steps of the simulating method.
> - $r$ — the number of random bits of the sample-based method.
> - $\delta$ — the additive error allowed in the risk of the simulated method.

## Remarks

- The source writes the sample size as `m`, the input dimension as `n`, and the batch size as `b`; this note writes $n$, $d$ and $B$. Thus its $O(mn)$ becomes $O(nd)$.
- The source also proves a neural-network version using a specific activation function when $\rho<\min\{1/(8B),1/12\}$, with a polynomial parameter count and runtime simulation of polynomial-time methods (Theorem 1a).
- The precision condition does not depend on the sample size $n$: it compares $\rho$ with the batch size $B$ alone. When it holds, the method can simulate every sample-based method up to $\delta$, and the source combines this with [[Finite-precision mini-batch gradient descent is simulable by statistical queries|Theorem 1c]] to locate $\mathsf{bSGD}$ between PAC and SQ learning (Section 3).
