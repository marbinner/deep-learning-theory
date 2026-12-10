---
type: definition
kind: quantity
aliases: [Phase boundary of compressed sensing]
summary: The largest sparsity, the number of nonzero signal coefficients per measurement, at which a recovery procedure still reconstructs the signal exactly in the large-system limit.
source: "[[donoho2009message]]"
locator: "Equation (12) and Section I-B"
frameworks: ["[[Approximate message passing]]"]
review: draft
---

The **sparsity threshold** of a recovery procedure in compressed sensing is the largest sparsity $\rho_{\mathrm{SE}}(\delta; \chi)$ — the limit of the number of nonzero coefficients of the signal per measurement, $k/n$ — at which the procedure still recovers the signal exactly, as $n, N \to \infty$ with $n/N \to \delta$ and $k/n \to \rho$. The source states the behaviour of each of the two thresholds of compressed sensing separately: above the linear-programming threshold the probability of exact reconstruction tends to zero exponentially fast, and below it to one (Section I-B); for the state-evolution threshold the source states that the formal MSE evolves to zero (Definition I.1, Region (I)) and observes that AMP converges exactly there (Finding 2). The source defines the threshold of state evolution through [[State evolution of approximate message passing]] as the supremum of the $\rho$ for which the formal MSE evolves to zero (equation (12)); the boundary for linear programming, $\rho_{\mathrm{CG}}(\delta; \chi)$, is defined differently, by combinatorial geometry, as the curve that separates the region where the probability of exact recovery tends to one from the region where it tends to zero (Section I-B). The two thresholds agree at every $\delta$ the source simulates, and are proved equal in the limit $\delta \to 0$ (Finding 1 and Theorem .4 of [[donoho2009message]]).

```quote
The partitioning of parameter space induces a notion of sparsity threshold, the minimal sparsity guarantee needed to obtain convergence of the formal MSE: [...] $\rho_{\mbox{\tiny\rm SE}}(\delta;{\chi},\lambda,F_{X})\equiv\sup\left\{\rho\,:\;(\delta,\rho,\lambda,F_{X})\in\mbox{Region (I)}\right\}\,.$
```

> [!notation]
> - $\rho_{\mathrm{SE}}$ — the sparsity threshold of state evolution: the largest sparsity at which the formal MSE of AMP evolves to zero, at a given undersampling fraction and signal model.
> - $\rho_{\mathrm{CG}}$ — the sparsity threshold of linear-programming reconstruction, computed by combinatorial geometry; the subscript stands for the source's "convex geometry".

## Remarks

- The threshold depends on the signal model $\chi$ and on the undersampling fraction $\delta$; at a fixed threshold parameter $\lambda$ it may depend on the distribution of the nonzero coefficients, which Proposition I.2 proves it does not for the three canonical models. The optimally tuned threshold is the supremum over $\lambda$ (equation (13)) and depends on neither $\lambda$ nor on the coefficient distribution.
- The source's notation keeps the threshold parameter and the coefficient distribution in the argument of $\rho_{\mathrm{SE}}$; this note writes the optimally tuned threshold, which the source defines as the supremum over $\lambda$ (equation (13)).