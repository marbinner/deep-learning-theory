---
type: assumption
summary: The forward weight matrices in the MNIST experiments are initialized uniformly on a centered interval whose scale is chosen by preliminary search.
axis: initialization
source: "[[lillicrap2014random]]"
locator: "Full Methods, Task (2)"
review: draft
---

The elements of the two forward weight matrices in the MNIST experiments are drawn independently from a uniform distribution on $[-\omega,\omega]$, where the scale $\omega$ is chosen by manually optimizing performance on the task, and the same scale is used for feedback alignment and backpropagation.

> [!notation]
> - $\omega$ — the half-width of the uniform initialization interval of the forward weights.

```quote
We manually optimized the initial scale of the $W_{0}$ and $W$ weight matrices and the learning rate, $\eta$, to give good performance with the backprop algorithm.
That is, the elements of $W_{0}$ and $W$ were drawn from the uniform distribution over $\left[-\omega,\omega\right]$ where $\omega$ was selected by looking at final performance on the test set.
The same scale for the forward matrices and learning rate were used with the feedback alignment algorithm.
In a similar fashion, the elements of the $B$ matrix were drawn from a uniform distribution over $\left[-\beta,\beta\right]$ with $\beta$ chosen by manual search.
```

## Remarks

The feedback matrix is drawn in the same way with its own independently selected half-width, which the source writes as `\beta`. The source says that many scales of the feedback matrix worked well, and that the chosen scale was fixed for all 20 simulations.
