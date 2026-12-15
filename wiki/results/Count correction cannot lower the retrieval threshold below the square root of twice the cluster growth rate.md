---
type: result
summary: "Under count correction the optimal fixed-temperature retrieval threshold is the square root of twice the cluster growth rate, and no choice of the inverse temperature after observing the scores lowers it."
rigor: proved
kind: theorem
provenance: published
source: "[[park2026multiplicity]]"
locator: "Theorem 3"
assumes: ["[[Gaussian distractor scores in supplied clusters]]", "[[Count correction divides each token weight by the supplied group size]]"]
uses: ["[[Scaled dot-product attention]]"]
architectures: ["[[Transformers]]"]
independent-of: [target, architecture, initialization, objective]
quantity: []
review: draft
---

Under [[Gaussian distractor scores in supplied clusters|Gaussian distractor scores in supplied clusters]] with [[Count correction divides each token weight by the supplied group size|count correction]], the fixed-temperature retrieval threshold

$$h_{\mathrm{cnt}}(\beta)=\frac{F(\beta)-\alpha_{2}}{\beta}$$

where $F$ is the two-level free energy of [[The retrieval threshold of attention to a planted item with clustered distractors]]. It is minimized uniquely at $\beta_{\mathrm{opt}}=\sqrt{2\alpha_{1}}$, with $\min_{\beta>0}h_{\mathrm{cnt}}(\beta)=\sqrt{2\alpha_{1}}$. No fixed inverse temperature retrieves when $s<\sqrt{2\alpha_{1}}$, and the fixed choice $\beta=\sqrt{2\alpha_{1}}$ retrieves when $s>\sqrt{2\alpha_{1}}$. The threshold cannot be lowered even by choosing $\beta$ after observing the realized distractor scores: when $s<\sqrt{2\alpha_{1}}$, the supremum of the planted mass over every choice of $\beta$ that is a function of the scores tends to zero in probability.

```quote
#### Theorem 3 (Optimal correction and adaptive-temperature lower bound) .

For $\alpha_{1},\alpha_{2}>0$ and $0<\rho<1$, the fixed-temperature retrieval threshold $h_{\mathrm{cnt}}(\beta)$ is minimized uniquely at $\beta_{\mathrm{opt}}=\sqrt{2\alpha_{1}}$:

(10)

$$\min_{\beta>0}h_{\mathrm{cnt}}(\beta)=\sqrt{2\alpha_{1}}.$$

Thus, no fixed $\beta$ retrieves when $s<\sqrt{2\alpha_{1}}$, whereas the fixed choice $\beta=\sqrt{2\alpha_{1}}$ retrieves when $s>\sqrt{2\alpha_{1}}$. Moreover, even if $\beta$ is selected after observing the realized distractor scores, [...] If $s<\sqrt{2\alpha_{1}}$, then $\sup_{\beta>0}A^{\mathrm{cnt}}_{*}(\beta)\xrightarrow{\mathbb{P}}0$, even when $\beta$ is chosen after observing all scores. If $s>\sqrt{2\alpha_{1}}$, the fixed choice in (10) gives $A^{\mathrm{cnt}}_{*}\xrightarrow{\mathbb{P}}1$.
```

> [!notation]
> - $h_{\mathrm{cnt}}$ — the count-corrected fixed-temperature retrieval threshold, $(F(\beta)-\alpha_{2})/\beta$: the planted signal $s$ that the correction needs at inverse temperature $\beta$. $F$ is the two-level free energy of [[The retrieval threshold of attention to a planted item with clustered distractors]].

## Proof

The source proves it in Appendix C ("Proof of Theorem 3"), from the limit of the corrected distractor log-weight $(\log\mathcal{Z}_{d}(\beta)-\log\mathrm{K}_{d})/(\beta d)$, which the free energy of [[The retrieval threshold of attention to a planted item with clustered distractors]] bounds from below by $\sqrt{2\alpha_{1}}$ for every inverse temperature.

## Remarks

- The count-correction threshold $\sqrt{2\alpha_{1}}$ depends only on the number of clusters, not on the within-cluster multiplicity $\alpha_{2}$: dividing out cluster size removes the multiplicity advantage but keeps the token-specific noise (Section 4).
- The correction does not change relative weights within or between equally sized clusters; in the basic model the planted item is the unique singleton, so group size alone reveals its location, and [[park2026multiplicity]] removes that shortcut in Corollary 6 by adding exponentially many singleton distractors.
- [[Averaging the scores within a cluster lowers the retrieval threshold below the count-correction threshold]] shows the strictly smaller threshold $\sqrt{2\rho\alpha_{1}}$ that averaging reaches.