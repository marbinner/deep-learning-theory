---
type: definition
kind: quantity
summary: The probability that a trained classifier predicts a different class from the teacher on a fresh input.
source: "[[phuong2021towards]]"
locator: "Section 3, Eq. (4)"
review: draft
---

The **transfer risk** of a classifier $h$ is the probability that it predicts a different class from the [[Linear teacher|teacher]] on an input drawn from the distribution,

$$R(h) = \mathbb{P}_{x \sim \mathcal{D}}\left[h(x) \neq h^\star(x)\right] .$$

It is the risk $R$ of the wiki with the zero-one loss whose label is the teacher's prediction, and not the loss against the true label of the task.

```quote
The student is trained until convergence, i.e. $\tau\to\infty$.
We measure the transfer risk of the trained student, defined as
the probability that its prediction differs from that of the teacher,

$$R(h)=\p_{\mathbf{x}\sim P_{\mathbf{x}}}{\left[h(\mathbf{x})\neq h^{*}(\mathbf{x})\right]}.$$
```

> [!notation]
> - $h$ — a classifier whose transfer risk is measured.

## Remarks

- The source writes the input distribution as `P_x`. The wiki's $\mathcal{D}$ is the distribution of the data, and here the label is a deterministic function of the input, so it is also the distribution of the inputs.
- The transfer risk is not the test error of the student against the labels of the task: a student can agree with the teacher on every input and still be wrong about the task, if the teacher is.
