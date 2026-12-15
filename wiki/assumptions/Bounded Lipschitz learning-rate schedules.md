---
type: assumption
summary: The learning rate of every layer is bounded and Lipschitz in time, so the schedules of the weights and of the biases do not jump or grow.
axis: algorithm
source: "[[nguyen2023rigorous]]"
locator: "Assumption 1"
review: draft
---

The learning rate of every layer is bounded and Lipschitz in time: the schedules that multiply the updates of the weights and of the biases at each step stay bounded, and a schedule changes by at most a constant times the change of time.

```quote
Assumption 1. The learning rate schedules are bounded and Lipschitz:

$$\displaystyle\max_{1\leq i\leq L}\left|\xi_{i}^{\mathbf{w}}\left(t\right)\right|,\quad\max_{2\leq i\leq L}\left|\xi_{i}^{\mathbf{b}}\left(t\right)\right|$$$$\displaystyle\leq K,$$

$$\displaystyle\max_{1\leq i\leq L}\left|\xi_{i}^{\mathbf{w}}\left(t\right)-\xi_{i}^{\mathbf{w}}\left(t^{\prime}\right)\right|,\quad\max_{2\leq i\leq L}\left|\xi_{i}^{\mathbf{b}}\left(t\right)-\xi_{i}^{\mathbf{b}}\left(t^{\prime}\right)\right|$$$$\displaystyle\leq K\left|t-t^{\prime}\right|.$$
```

## Remarks

- The source writes the schedules as `\xi`, with a superscript for the weights and one for the biases; the statement above says what they are without the source's letters.
- The source allows the schedules to take non-positive values (Section 2.1), so this condition bounds them and does not ask that they stay positive.
- A constant schedule bounded by the same constant meets the condition.
