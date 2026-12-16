---
type: result
summary: "When the batch size times the squared gradient precision exceeds a logarithmic quantity in the steps and parameters, finite-precision mini-batch gradient descent is simulated by statistical queries of tolerance one eighth of the precision."
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2021power]]"
locator: "Theorem 1c"
assumes: ["[[Finite-precision mini-batch stochastic gradient descent]]", "[[Statistical query algorithm (definition)]]", "[[Coarse gradient precision relative to batch size]]", "[[Squared loss for finite-precision gradient descent]]", "[[Binary input vectors and binary labels]]"]
independent-of: [architecture, initialization]
about: ["[[Finite precision and statistical query bounds]]"]
review: draft
---

Let $C$ be the constant of the theorem and let $\delta>0$. Suppose a [[Finite-precision mini-batch stochastic gradient descent]] method has $T$ steps, $p$ parameters, batch size $B$, gradient precision $\rho>0$, and satisfies

$$B\rho^{2}>C\log(Tp/\delta).$$

Then for every source distribution $\mathcal{D}$ over $\{0,1\}^d\times\{0,1\}$ there is a [[Statistical query algorithm (definition)|statistical query algorithm]] that makes at most $Tp$ queries, each answered within tolerance $\tau=\rho/8$, uses the same randomization, and returns a predictor whose risk is at most that of the mini-batch method plus $\delta$. The same implication holds for polynomial-time versions implemented by neural networks with a polynomial-time computable activation, in polynomial time in $T$, $1/\rho$, $B$, $p$, $r$ (the number of random bits of the method) and $1/\delta$.

```quote
There exists a constant $C$ such that for all $\delta>0$,
for all $T$, $\rho$, $b$, $p$, $r$, such that $b\rho^{2}>C\log(Tp/\delta)$, it holds that

$${\mathsf{SQ}}(k^{\prime}=Tp,\tau^{\prime}=\frac{\rho}{8},r^{\prime}=r)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{bSGD}}(T,{\bm{\rho}},{\bm{b}},p,r)\,.$$

Furthermore, for all poly-time computable activations $\sigma$, it holds that

$${\mathsf{SQ_{TM}}}\left(k^{\prime}=Tp,\tau^{\prime}=\frac{\rho}{8},r^{\prime}=r,\textsc{Time}^{\prime}=\mathrm{poly}(T,\frac{1}{\rho},b,p,r,\frac{1}{\delta})\right)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{bSGD^{\sigma}_{NN}}}(T,{\bm{\rho}},{\bm{b}},p,r).$$
```

> [!notation]
> - $C$ — a constant independent of the other parameters of the theorem.
> - $\delta$ — the additive error allowed in the risk of the simulated method.
> - $r$ — the number of random bits of the mini-batch method.

## Remarks

- The source writes the batch size as `b`; this note writes $B$.
- The query count is $Tp$, one scalar query per gradient coordinate per step, and the tolerance is $\rho/8$. The condition is a threshold on the batch size relative to the precision: larger batches or coarser precision make the run no more powerful than statistical queries at tolerance $\rho/8$.
- The source states the complementary direction in [[Statistical query methods are simulable by mini-batch finite-precision gradient descent|Theorem 1d]] and the fine-precision PAC simulation in [[Fine-precision mini-batch gradient descent simulates PAC learning|Theorem 1a]].
