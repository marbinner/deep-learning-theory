---
type: assumption
summary: The labels are the values of a linear function of the inputs, with no noise.
axis: target
source: "[[huh2023low]]"
locator: "Section 1, Section 2.4 and Appendix M"
review: draft
---

The labels are the values of a linear function of the inputs, $y = F x$ for a fixed matrix $F$, with no noise. The rank of $F$ is a property of the task that the source varies.

> [!notation]
> - $F$ — the matrix of the linear target; its rank is the rank of the task.

```quote
Our analysis begins with a non-intuitive observation that over-parameterization hurts the ability to overfit simple linear functions. We trained ReLU networks with varying depths on a set of linear regression tasks $Y=W^{*}X$. For some randomly sampled $X$, we minimize the least-squares error between the prediction $\hat{Y}$ and the ground-truth targets $Y$.
```

## Remarks

- The task of the high-rank linear-function experiment of [[huh2023low]]: the target matrix $F$ has rank in $\{1, 4, 16, 32, 64\}$, and its rank is varied to see how depth affects the fit. Section 2.4 of the source calls $\operatorname{rank}(W^{\star})$ the task rank.
- The noiseless condition is what the source's least-squares experiment of Section 1 uses; Appendix M of [[huh2023low]] extends the analysis to noisy observations, where the noise makes the relation between the inputs and the labels appear full-rank even when $W^{\star}$ is low-rank, and there the target of the main experiment is not this condition.
- The source writes the target matrix as `W^{*}` and the inputs as `X`; this note writes the task as $y = F x$ as in [[Deep networks cannot fit high-rank linear functions]].