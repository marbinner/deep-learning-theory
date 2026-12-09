---
type: assumption
aliases: [Optimal ridge penalty, Optimal ridge regularization]
summary: The strength of the ridge penalty is the one that minimizes the expected test risk for the given number of samples and size of the model.
axis: objective
source: "[[nakkiran2021optimal]]"
locator: "Section 2, Eqs. (4) and (5)"
review: draft
---

The strength of the ridge penalty is not fixed in advance. It is the value $\lambda^\star \ge 0$ that minimizes the expected test risk of the ridge estimator, for the number of samples and the size of the model at hand:

$$\lambda^\star = \arg\min_{\lambda \ge 0} \bar R_\lambda ,$$

where $\bar R_\lambda$ is the risk of the ridge estimator with penalty $\lambda$, averaged over the draw of the training set.

> [!notation]
> - $\bar R_\lambda$ — the expected test risk of the ridge estimator with penalty $\lambda$: its risk, averaged over the draw of the training set.

```quote
Let $\lambda^{\textup{opt}}_{n}$ be the optimal ridge parameter (that achieves the minimum expected risk) given $n$ samples:
```

## Remarks

- The source writes the optimal strength as `λ^opt`, with the number of samples or the size of the model as a subscript.
- The expected risk is an average over the distribution of the data, and it depends on the true coefficient vector. The optimal strength is therefore a property of the problem and is not computed from the training set.
