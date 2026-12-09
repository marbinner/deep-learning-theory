---
type: assumption
aliases: [Random signs prior on the coefficient vector, PriorSigns]
summary: The coefficient vector is a fixed vector with the signs of its coordinates flipped independently with probability one half.
axis: target
source: "[[tsigler2022benign]]"
locator: "Section 4"
review: draft
---

The coefficient vector $\theta^\star$ is drawn from a prior as follows: one starts with a fixed vector $\bar\theta$ and flips the signs of all its coordinates independently with probability $0.5$.

```quote
PriorSigns($\bar{\theta}$)

Assume that $\theta^{*}$ is sampled from a prior distribution in the following way: one starts with vector $\bar{\theta}$ and flips signs of all its coordinates with probability $0.5$ independently.
```

## Remarks

- This is the assumption of the lower bounds of [[tsigler2022benign]] on the bias of ridge regression; together with [[independent coordinates]] it yields [[Negative regularization can be optimal when the tail is too regularizing]].
- It is a prior on the target, not a property of the data: the noise law is untouched, and the magnitude $\lVert\theta^\star\rVert_\Sigma$ is the same for every sign pattern.
- The source's notation is `\bar{\theta}` for the fixed vector; this wiki writes it $\bar\theta$ as well.