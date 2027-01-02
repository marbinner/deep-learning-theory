---
type: assumption
summary: The retrieval target is a stored descendant pattern of the condensed block, counted as retrieved only when its readout overlap passes the source's contrast criterion against the other descendant overlaps.
axis: target
models: ["[[Hopfield network]]"]
source: "[[callegaris2026dmft]]"
locator: "Section IV, Eq. (41)"
review: draft
---

The **retrieval target** is a stored descendant of the condensed block. With multiple descendants and correlation with the ancestor below one, subtract the largest competing readout overlap from the target overlap. Divide this difference by one minus the squared correlation with the ancestor. The target counts as retrieved if the resulting contrast at the observation time is at least one half. For a single descendant, the target overlap itself must reach one half.

```quote
We define the normalized readout contrast

$$\Delta(t)=\frac{M_{1}(t)-\max_{2\leq\nu\leq s}M_{\nu}(t)}{1-b^{2}},$$ (41)

for $s>1$ and $b<1$. [...]
We count the target as retrieved when $\Delta(T)\geq 1/2$ at the observation time $T$. For $s=1$ the criterion is $M_{1}(T)\geq 1/2$. Non-target retrieval satisfies the same contrast between the largest and second-largest descendant overlaps.
```

## Remarks

- The source writes the target pattern as `\xi^{1,1}` and the readout overlaps as `M_{\nu}(T)`; the contrast criterion is Eq. (41) of [[callegaris2026dmft]].
- This target condition is used by the re-entrant retrieval result of [[Retrieval of a descendant is re-entrant in loading for hierarchical patterns]].
