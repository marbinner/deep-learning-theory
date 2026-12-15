---
type: assumption
summary: The plan between the empirical measures of the batch converges weakly to the plan between the two population distributions.
axis: data
source: "[[pooladian2023multisample]]"
locator: "Assumption (A3)"
review: draft
---

Let $q_0$ and $q_1$ be the two endpoint distributions and $q$ the optimal plan between them under the squared distance. Draw $N$ samples of each from them and let $q^N$ be the plan between the two empirical measures, the measure that puts mass $1/N$ on each sample. The condition is that $q^N$ converges weakly to $q$ almost surely, as the batch size $N$ grows.

```quote
(A3) We assume that almost surely w.r.t. the draw of $\bm{X}_{0}$ and $\bm{X}_{1}$, $q^{k}$ converges weakly to $q$ as $k\to\infty$.
```

> [!notation]
> - $q^N$ — the plan between the two empirical measures of the batch: mass $1/N$ on each of the $N$ pairs of samples, weighted by the plan computed on them.
> - $N$ — the number of samples of each distribution in the batch.

## Remarks

- The condition is about the coupling computed on a finite batch approaching the coupling of the population, so it is a condition on the data and on the algorithm that computes the coupling, not on the network.
- It is the assumption the source proves rather than assumes for the coupling it uses: with the exact optimal transport plan inside each batch, the plan of the batch converges weakly to the plan of the population (Proposition D.1 of [[pooladian2023multisample]], from its Theorem D.6 — Theorem 3.2 of Cuesta-Albertos, Matrán and Tuero-Diaz — on convergence in distribution of optimal couplings between weakly converging measures). For any other rule that pairs the samples it is an extra hypothesis.
- Weak convergence of the plans says nothing about the rate, and the source's theorem takes the limit in the batch size at a fixed pair of distributions.