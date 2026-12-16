---
type: result
summary: "If the gradient precision is finer than the inverse of eight times the sample size, full-batch gradient descent on that sample can simulate any sample-based learning method with no additive error."
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2021power]]"
locator: "Theorem 3a"
assumes: ["[[Finite-precision full-batch gradient descent]]", "[[Fine gradient precision relative to sample size]]", "[[Squared loss for finite-precision gradient descent]]", "[[Binary input vectors and binary labels]]"]
independent-of: [architecture, initialization]
about: ["[[Finite precision and statistical query bounds]]"]
review: draft
---

Let $n$ be the sample size, $d$ the input dimension, and suppose $\rho<1/(8n)$ for the gradient precision $\rho>0$. For every learning method that takes $n$ examples and returns a predictor using some random bits, there is a [[Finite-precision full-batch gradient descent]] method with $T'=O(nd)$ steps on a fixed sample of size $n$, the same precision $\rho$, $r+O(nd)$ parameters where $r$ is the number of random bits of the sample-based method, and the same random bits, whose expected risk is at most that of the sample-based method for every source distribution $\mathcal{D}$ over $\{0,1\}^d\times\{0,1\}$, with no additive error.

```quote
For all $m$ and $\rho<1/(8m)$ and for all $r$, it holds that

$${\mathsf{fbGD}}(T^{\prime}=O(mn),{\bm{\rho}},{\bm{m}^{\prime}}=m,p^{\prime},r^{\prime})\penalty\ \preceq_{0}\penalty\ {\mathsf{PAC}}(m,r)\,.$$

where $p^{\prime}=r+O(mn)$ and $r^{\prime}=r$.
```

> [!notation]
> - $T'$ — the number of gradient steps of the simulating method.
> - $r$ — the number of random bits of the sample-based method that is simulated.

## Remarks

- The source writes the sample size as `m` and the input dimension as `n`; this note writes $n$ and $d$, the wiki's symbols. Thus its $O(mn)$ becomes $O(nd)$.
- The source also proves a neural-network version with a fixed piecewise-linear activation, at the same precision condition, whose parameter count is polynomial in $n$, $d$, $r$, the runtime and $1/\rho$ (Theorem 3a). The statement above gives the general differentiable-model part.
- The precision condition depends on the sample size $n$, not on the number of steps or parameters: for polynomially many samples it asks for logarithmically many bits of precision. The source's [[Finite-precision full-batch gradient descent is simulable by statistical queries|Theorem 3c]] gives the complementary low-precision limitation.
