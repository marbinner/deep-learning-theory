---
type: assumption
summary: The retrieval target is a stored descendant pattern of the condensed block, counted as retrieved only when its readout overlap passes the source's contrast criterion against the other descendant overlaps.
axis: target
models: ["[[Hopfield network]]"]
source: "[[callegaris2026dmft]]"
locator: "Section IV, Eq. (41)"
review: draft
---

The **retrieval target is a stored descendant pattern** of the condensed block. A large target overlap alone does not distinguish individual retrieval from a symmetric mixed state; a pattern is counted as retrieved only when it passes the source's contrast criterion of Eq. (41): the difference between the largest and second-largest descendant readout overlaps, divided by one minus the squared correlation, is at least one half for more than one pattern and correlation below one, while for a single pattern the criterion is a readout overlap of at least one half. Non-target retrieval satisfies the same contrast between the largest and second-largest descendant overlaps.

```quote
A large target overlap alone does not distinguish individual retrieval from
a symmetric mixed state. We therefore count the retrieval pattern
$\xi^{1,1}$ as retrieved when

$$\frac{M_{1}(T)-\max_{\nu>1}M_{\nu}(T)}{1-b^{2}}\geq\frac{1}{2},$$

(41)

for $s>1$ and $b<1$. For $s=1$, the criterion is $M_{1}(T)\geq 1/2$.
Non-target retrieval satisfies the same contrast between the largest and
second-largest descendant overlaps.
```

## Remarks

- The source writes the target pattern as `\xi^{1,1}` and the readout overlaps as `M_{\nu}(T)`; the contrast criterion is Eq. (41) of [[callegaris2026dmft]].
- This target condition is used by the re-entrant retrieval result of [[Retrieval of a descendant is re-entrant in loading for hierarchical patterns]].
