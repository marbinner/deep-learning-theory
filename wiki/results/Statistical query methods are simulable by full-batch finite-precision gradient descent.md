---
type: result
summary: "A statistical query method with k queries and tolerance tau is simulated by full-batch gradient descent with precision tau over sixteen, 2k steps, and a sample size condition."
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2021power]]"
locator: "Theorem 3d"
assumes: ["[[Finite-precision full-batch gradient descent]]", "[[Statistical query algorithm (definition)]]", "[[Precision and sample size for simulating statistical queries by full-batch descent]]", "[[Squared loss for finite-precision gradient descent]]", "[[Binary input vectors and binary labels]]"]
independent-of: [architecture, initialization]
about: ["[[Finite precision and statistical query bounds]]"]
review: draft
---

Let $C$ be the constant of the theorem and let $\delta>0$. Let a [[Statistical query algorithm (definition)|statistical query algorithm]] make $k$ queries of tolerance $\tau>0$. Suppose the gradient precision is $\rho=\tau/16$ and the sample size $n$ satisfies

$$n\rho^{2}>C\bigl(k\log(1/\rho)+\log(1/\delta)\bigr).$$

Then there is a [[Finite-precision full-batch gradient descent]] method with $2k$ steps, sample size $n$, precision $\rho$, and polynomially many parameters, using the same randomization, whose expected risk is at most that of the statistical query algorithm plus $\delta$ for every source distribution $\mathcal{D}$ over $\{0,1\}^d\times\{0,1\}$.

```quote
There exists a constant $C$ such that for all $\delta>0$, for all $k,\tau,r$, it holds for $m,\rho$ such that $\rho=\tau/16$, $m\rho^{2}>C(k\log(1/\rho)+\log(1/\delta))$ that

$${\mathsf{fbGD}}(T^{\prime}=2k,{\bm{\rho}},{\bm{m}},p^{\prime}=r+2T,r^{\prime}=r)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{SQ}}(k,\tau,r)\,.$$
```

> [!notation]
> - $C$ — a constant independent of the other parameters of the theorem.
> - $\delta$ — the additive error allowed in the risk of the simulated method.

## Remarks

- The source writes the sample size as `m`; this note writes $n$.
- The source also states a neural-network version with a fixed piecewise-linear activation, with polynomially many parameters in $k$, $1/\tau$, the randomness, the runtime of the simulated statistical query machine and $1/\delta$ (Theorem 3d).
- The sample-size condition is the same as in the opposite direction [[Finite-precision full-batch gradient descent is simulable by statistical queries|Theorem 3c]], with $k$ queries in place of $Tp$ gradient coordinates; the precision is $\rho=\tau/16$ rather than $\rho/8$.
