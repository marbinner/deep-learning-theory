---
type: result
summary: "Averaging the scores within each cluster before exponentiation suppresses the token-specific noise, and its optimal retrieval threshold is the strictly smaller square root of twice the correlation times the cluster growth rate."
rigor: proved
kind: theorem
provenance: published
source: "[[park2026multiplicity]]"
locator: "Theorem 5"
assumes: ["[[Gaussian distractor scores in supplied clusters]]", "[[Averaging replaces the scores of a cluster by their mean before exponentiation]]"]
uses: ["[[Scaled dot-product attention]]"]
architectures: ["[[Transformers]]"]
independent-of: [target, architecture, initialization, objective]
quantity: []
review: draft
---

Under [[Gaussian distractor scores in supplied clusters|Gaussian distractor scores in supplied clusters]] with [[Averaging replaces the scores of a cluster by their mean before exponentiation|averaging]], the normalized distractor log-weight converges to the one-level free energy $\mathrm{f}(\beta;\alpha_{1},\rho)$ of [[The retrieval threshold of attention to a planted item with clustered distractors]], and the averaging threshold

$$h_{\mathrm{avg}}(\beta)=\frac{\mathrm{f}(\beta;\alpha_{1},\rho)}{\beta}$$

has minimum $\inf_{\beta>0}h_{\mathrm{avg}}(\beta)=\sqrt{2\rho\alpha_{1}}$, which is strictly smaller than the count-correction minimum $\sqrt{2\alpha_{1}}$. For every fixed inverse temperature at least $b_{1}=\sqrt{2\alpha_{1}/\rho}$, averaging retrieves whenever $s>\sqrt{2\rho\alpha_{1}}$; on the interval $\sqrt{2\rho\alpha_{1}}<s<\sqrt{2\alpha_{1}}$ count correction fails even if its inverse temperature is selected after observing all distractor scores.

```quote
#### Theorem 5 (Count correction versus averaging) .

For every fixed collection of token scores, $\mathcal{Z}_{d}^{\mathrm{avg}}\leq\mathcal{Z}_{d}/m_{d}$ and $A^{\mathrm{avg}}_{*}\geq A^{\mathrm{cnt}}_{*}$. Under the Gaussian score model in (2), [...] Thus averaging retrieves when $s>h_{\mathrm{avg}}(\beta)$ and fails when $s<h_{\mathrm{avg}}(\beta)$. Optimizing over $\beta$ gives

(14)

$$\inf_{\beta>0}h_{\mathrm{avg}}(\beta)=\sqrt{2\rho\alpha_{1}}<\sqrt{2\alpha_{1}}=\inf_{\beta>0}h_{\mathrm{cnt}}(\beta).$$

Consequently, if $\sqrt{2\rho\alpha_{1}}<s<\sqrt{2\alpha_{1}}$, averaging retrieves with any fixed $\beta\geq b_{1}$, while count correction fails even if its $\beta$ is selected after observing all distractor scores.
```

> [!notation]
> - $h_{\mathrm{avg}}$ — the averaging fixed-temperature retrieval threshold, $\mathrm{f}(\beta;\alpha_{1},\rho)/\beta$: the planted signal $s$ that averaging needs at inverse temperature $\beta$. $\mathrm{f}$ is the one-level free energy of [[The retrieval threshold of attention to a planted item with clustered distractors]].
> - $b_{1}$ — the inverse-temperature scale $\sqrt{2\alpha_{1}/\rho}$ at which the parent and child freezing transitions meet in the free energy of [[The retrieval threshold of attention to a planted item with clustered distractors]].

## Proof

The source proves it in Appendix D ("Proof of Theorem 5"): the comparison $A^{\mathrm{avg}}_{\star}\geq A^{\mathrm{cnt}}_{\star}$ follows from Jensen's inequality, and the Gaussian limit follows because the averaged cluster scores behave like the $M_{d}$ independent shared components $\sqrt{\rho d}G_{a}$.

## Remarks

- The width of the separation interval is $\sqrt{2\alpha_{1}}(1-\sqrt{\rho})$: it vanishes as $\rho\to1$ and is widest at $\rho\to0$ (Section 5).
- The result assumes the groups are supplied correctly and that the planted item is a singleton; it does not claim that arbitrary clustering or merging improves attention (Section 5).
- Averaging may erase the target when a supplied group mixes relevant and irrelevant items (Section 6); the frozen-encoder experiment of [[park2026multiplicity]] shows this collapse on learned sentence scores.
- [[Count correction cannot lower the retrieval threshold below the square root of twice the cluster growth rate]] fixes the count-correction threshold that this threshold is compared with.