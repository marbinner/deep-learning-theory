---
type: assumption
summary: At a fixed ideal difficulty score the two labels that attain it are equally likely, so the joint distribution of inputs and labels is symmetric about the optimal linear predictor.
axis: [data, target]
source: "[[weinshall2020theory]]"
locator: "Section 3.1, Eq. (7)"
models: ["[[Linear regression]]"]
review: draft
---

At a fixed [[Ideal difficulty score|ideal difficulty score]], the two labels that attain that score are equally likely. Equivalently, the joint distribution of inputs and labels is symmetric about the optimal linear predictor: for every input $x$ and every $u$, the density of $(x, x^\top w^\star + u)$ equals the density of $(x, x^\top w^\star - u)$, where $w^\star$ is the coefficient vector of the optimal hypothesis.

```quote
We assume that both labels are equally likely, and therefore [...] This assumption implies a symmetrical data distribution
```

> [!notation]
> - $u$ — the signed label error of an example, $y - x^\top w^\star$.
> - $w^\star$ — the coefficient vector of the optimal linear hypothesis.

## Remarks

- The paper writes the optimal coefficient vector as `w̄`; this note writes it $w^\star$, the wiki's mark for an optimum.
- The assumption is on the joint distribution of inputs and labels, not on the marginal of the inputs, which is why it restricts both the data and the target.
- The appendix of the source relaxes it in a Bayesian framework: it is enough that the conditional marginal distribution of the inputs, averaged over a prior on the data distribution, does not depend on the label (Appendix A).
