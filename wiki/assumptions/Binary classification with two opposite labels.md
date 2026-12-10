---
type: assumption
summary: The task is binary classification, and the true label of an example is a random variable that takes one of two opposite values.
axis: target
source: "[[choromanska2015loss]]"
locator: "Section 3.4"
review: draft
---

The task is binary classification. The true label of an example is a random variable that takes one of two opposite values: for the absolute loss the two are the largest value that the output of the network can take and its negative, and for the hinge loss they are $1$ and $-1$. The source also uses that the output is a symmetric random quantity, so that multiplying it by the label does not change its distribution.

```quote
where $Y_{t}$ is a random variable corresponding to the true data labeling that takes values $-S$ or $S$ in case of the absolute loss, where $S=\sup_{\bf{w}}{\hat{Y}}$, and $-1$ or $1$ in case of the hinge loss.
```

## Remarks

- The source writes the true label `$Y_{t}$` and the largest value of the output `$S`; this wiki writes the label $y$ and gives that value no letter.
- With two opposite labels the sign of the output carries the whole prediction, and the source uses the symmetry of the output to move the label into a constant: in the case of the absolute loss the label is absorbed into the additive constant of the loss, and in the case of the hinge loss it drops out because multiplying the output by the label leaves its distribution unchanged ([[choromanska2015loss]], Section 3.4).
- The source does not say that the two values are equally likely, and this note does not either.
- The source states this for the theoretical part of the paper. Its experiments are on a downsampled MNIST whose labelling it does not describe, so this condition is not one of the empirical finding on this page.
