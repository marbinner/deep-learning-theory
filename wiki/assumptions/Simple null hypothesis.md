---
type: assumption
summary: The hypothesis under test is a single distribution on samples, not a family of them.
axis: data
source: "[[grunwald2019minimum]]"
locator: "Section 3.3"
review: draft
---

The model under test is a **simple null hypothesis**: it consists of one distribution $q_0$ on samples of length $n$, not a family of distributions. The alternative is any distribution on the same samples, and the question is how much better the alternative compresses the data than $q_0$ does. The condition is on the data, since the null hypothesis is a distribution of the data.

```quote
In this subsection we view, for notational convenience, the elements of ${\cal M}_{j}$ as probability distributions $P_{\theta}$ with densities or mass functions $p_{\theta}$. ${\cal M}_{0}=\{P_{0}\}$ represents a simple (singleton) hypothesis, there is a strong additional motivation for using MDL as a hypothesis testing method, and in particular, for quantifying the evidence against ${\cal M}_{0}$ in terms of
```

> [!notation]
> - $q_0$ — the distribution of the null hypothesis: a single distribution on samples.

## Remarks

- The survey states the no-hypercompression inequality for this case, and reports that for a composite null hypothesis, in which the null is a family, the inequality usually holds only for some distribution in the family, which is why a separate construction is needed for composite nulls.
- This is a condition on the data alone: it fixes which distribution the data would follow if the null were true, and says nothing about the target, the architecture or the algorithm.
