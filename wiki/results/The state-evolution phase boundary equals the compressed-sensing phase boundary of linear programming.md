---
type: result
summary: The sparsity threshold of state evolution for optimally tuned AMP equals the phase boundary of linear-programming reconstruction at every undersampling fraction simulated; proved equal only as undersampling tends to zero.
rigor: empirical
provenance: published
source: "[[donoho2009message]]"
locator: "Finding 1; Theorem .4 of the supporting information"
assumes: ["[[Gaussian measurement matrix]]", "[[Canonical sparsity models of compressed sensing]]", "[[Proportional asymptotics]]", "[[Optimally tuned approximate message passing]]"]
uses: ["[[Approximate message passing (algorithm)]]", "[[State evolution of approximate message passing]]", "[[Sparsity threshold]]"]
unreported: [architecture, initialization, objective]
quantity: ["[[Sparsity threshold]]"]
frameworks: ["[[Approximate message passing]]"]
review: draft
---

For the compressed sensing problem with a [[Gaussian measurement matrix]], a signal of one of the [[Canonical sparsity models of compressed sensing]], and the [[Proportional asymptotics]] limit $n, N \to \infty$ with $n/N \to \delta$ fixed, the [[Sparsity threshold]] $\rho_{\mathrm{SE}}(\delta; \chi)$ of the [[State evolution of approximate message passing]] of optimally tuned [[Approximate message passing (algorithm)]] equals the threshold $\rho_{\mathrm{CG}}(\delta; \chi)$ of the corresponding linear-programming reconstruction, the curve that combinatorial geometry computes and that separates, in the $(\delta, \rho)$ plane, the region where the probability of exact recovery tends to one from the region where it tends to zero. The agreement is numerical at every $\delta \in (0, 1)$ the source simulates; it is proved only in the limit $\delta \to 0$, for $\chi \in \{+, \pm\}$, where both thresholds behave as $1/(2 \log \delta)$.

```quote
For the three canonical problems ${\chi}\in\{{+},{\pm},{\Box}\}$, and for any $\delta\in(0,1)$ [...] $\rho_{\mbox{\tiny\rm SE}}(\delta;{\chi})=\rho_{\mbox{\tiny\rm CG}}(\delta;{\chi})\,.$ [...] In short, the formal MSE evolves to zero exactly over the same region of $(\delta,\rho)$ phase space as does the phase diagram for the corresponding convex optimization!
```

## Method

The source evaluates the state-evolution threshold numerically from the MSE map and compares it with the boundary computed independently by combinatorial geometry. Figure 1 shows the AMP boundary at signal lengths $N = 1000$ and $1000$ iterations, with a grid of $\rho$ values at each $\delta$ of 50 random problems per value, read at the 50th percentile of the response curve; the supporting information's own protocol is different: typically 30 equispaced values of $\delta$ between $0.02$ and $0.99$, 20 values of $\rho$ within $1/10$ of the predicted boundary (focused search), 20 problem instances per $(\delta, \rho)$ point, and the transition at the 50% point of a logistic fit of the success probability (supporting information). The rigorous part is Theorem .4 of the supporting information: for $\chi \in \{+, \pm\}$, $\rho_{\mathrm{CG}}(\delta; \chi)/\rho_{\mathrm{SE}}(\delta; \chi) \to 1$ as $\delta \to 0$, proved by combining the asymptotics of the minimax threshold risk with Donoho and Tanner's $\rho_{\mathrm{CG}}(\delta, \chi) \sim 1/(2 \log \delta)$.

## Remarks

- The equality is a statement about thresholds in the large-system limit, not about the error at a finite size: at finite $N$ the transition is a crossover, and the source's own simulations locate it by a percentile of the response curve.
- The source reports that AMP achieves the same sparsity-undersampling tradeoff as the corresponding LP reconstruction, and that solving those LPs is substantially more expensive in applications (Sections I, -T). It does not say AMP is optimal among all algorithms, and for the box model $\chi = \Box$ only the numerical agreement is stated.
- The proof of the $\delta \to 0$ limit is in the supporting information of [[donoho2009message]], Theorem .4.
- The result names no model system or architecture: compressed sensing with a random measurement matrix is an estimation problem, not a network, and the hubs plan no page for it.