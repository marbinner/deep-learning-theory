---
type: result
summary: "When the sample size times the squared gradient precision is large enough, every finite-precision full-batch gradient descent run is simulated up to small error by statistical queries of tolerance one eighth of the precision."
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2021power]]"
locator: "Theorem 3c"
assumes: ["[[Finite-precision full-batch gradient descent]]", "[[Statistical query algorithm (definition)]]", "[[Coarse gradient precision relative to sample size]]", "[[Squared loss for finite-precision gradient descent]]", "[[Binary input vectors and binary labels]]"]
independent-of: [architecture, initialization]
about: ["[[Finite precision and statistical query bounds]]"]
review: draft
---

Let $C$ be the constant of the theorem and let $\delta>0$. Suppose a [[Finite-precision full-batch gradient descent]] run has $T$ steps, $p$ parameters, sample size $n$ and gradient precision $\rho>0$, and satisfies

$$n\rho^{2}>C\bigl(Tp\log(1/\rho)+\log(1/\delta)\bigr).$$

Then for every source distribution $\mathcal{D}$ over $\{0,1\}^d\times\{0,1\}$ there is a [[Statistical query algorithm (definition)|statistical query algorithm]] that makes at most $Tp$ queries, each answered within tolerance $\tau=\rho/8$, uses the same randomization, and returns a predictor whose risk is at most that of the gradient descent run plus $\delta$. The same implication holds for polynomial-time versions implemented by neural networks with a polynomial-time computable activation, in polynomial time in $T$, $1/\rho$, $n$, $p$, $r$ (the number of random bits of the method) and $1/\delta$.

```quote
There exists a constant $C$ such that for all $\delta>0$, for all $T$, $\rho$, $m$, $p$, $r$, such that $m\rho^{2}>C(Tp\log(1/\rho)+\log(1/\delta))$, it holds that

$${\mathsf{SQ}}(k^{\prime}=Tp,\tau^{\prime}=\frac{\rho}{8},r^{\prime}=r)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{fbGD}}(T,{\bm{\rho}},{\bm{m}},p,r)\,.$$

Furthermore, for all poly-time computable activations $\sigma$, it holds that

$${\mathsf{SQ_{TM}}}\left(k^{\prime}=Tp,\tau^{\prime}=\frac{\rho}{8},r^{\prime}=r,\textsc{Time}^{\prime}=\mathrm{poly}(T,\rho^{-1},m,p,r,\delta^{-1})\right)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{fbGD^{\sigma}_{NN}}}(T,{\bm{\rho}},{\bm{m}},p,r).$$
```

> [!notation]
> - $C$ — a constant independent of the other parameters of the theorem.
> - $\delta$ — the additive error allowed in the risk of the simulated method.
> - $r$ — the number of random bits of the gradient descent method.

## Remarks

- The source writes the sample size as `m`; this note writes $n$, the wiki's symbol for the number of training examples.
- The query count is $Tp$: one scalar query for each of the $p$ gradient coordinates at each of the $T$ steps, and the query tolerance is $\rho/8$.
- The source states in Section 6 that this sample-size threshold is not tight in $T$ and $p$: it is polynomial in them, unlike the logarithmic dependence of the mini-batch conversion of [[Finite-precision mini-batch gradient descent is simulable by statistical queries|Theorem 1c]]. It leaves open whether constant precision with polynomial $T$ and $p$ suffices to simulate every sample-based method.
- The theorem holds for every source distribution on $\{0,1\}^d\times\{0,1\}$ and every differentiable model; no further condition is imposed on the data distribution or the target class ([[abbe2021power]], Theorem 3c).
