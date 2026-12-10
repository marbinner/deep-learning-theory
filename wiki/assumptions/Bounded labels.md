---
type: assumption
summary: Every training label is bounded in absolute value by a constant that does not depend on the sample size or the network.
axis: target
source: "[[du2019gradient]]"
locator: "Theorem 5.1"
review: draft
---

The training labels satisfy $|y_i| = O(1)$ for every $i$: there is a constant, independent of the number of samples, of the width and of the depth, that bounds them. The labels need not come from a target function and need not be consistent with any function of the inputs.

```quote
Assume for all $i\in[n]$, $\left\|\mathbf{x}_{i}\right\|_{2}=1$, $\left|y_{i}\right|=O(1)$ and the number of hidden nodes per layer
```

## Remarks

- The condition is used to bound the training loss at initialization: the loss is $\frac{1}{2}\sum_i (f(x_i;\theta_0) - y_i)^2$, and the labels enter it with their squares.
- It is a condition on the labels alone, not on a target function; the source makes no assumption that the labels are realizable by the network.
