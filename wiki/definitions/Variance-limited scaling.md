---
type: definition
kind: property
summary: Variance-limited scaling is the regime in which the loss approaches its infinite-data or infinite-width limit with a correction of order one over the dataset size or width, and of order one over the square root of the parameters.
source: "[[bahri2024explaining]]"
locator: "Sections 1.1 and 2.1"
review: draft
---

**Variance-limited scaling** is the regime in which one of the dataset size or the width is grown while the other is effectively infinite, and the loss approaches its limit with a correction proportional to the variance of the trained network's output. Growing the dataset size gives

$$R(n) - R(\infty) = O\!\left(n^{-1}\right),$$

and growing the width gives $R(m) - R(\infty) = O(m^{-1})$. In a linear model the same argument gives a correction of order $p^{-1}$ in the number of parameters $p$; in a deep network the source gives the rate in the width, $1/\sqrt{p} \propto 1/m$, so a correction of order $p^{-1/2}$ in the parameter count follows from the width growing as the square root of the parameter count. The variance is that of the network output over draws of the training set, of the initialization and of the optimization seed.

```quote
Specifically, if we fix one of $D,P$ and study scaling with respect to the other parameter as it becomes arbitrarily large, then the difference between the finite test loss and its limiting value scales as $1/x$, i.e. as a power law with exponent $1$, with $x=D$ or $\sqrt{P}\propto$ width in deep networks and $x=D$ or $P$ in linear models.
```

## Remarks

- The mechanism behind the name, from Sections 1.1 and 2.1: the trained network fluctuates around its infinite-size value, and a smooth loss inherits the variance of those fluctuations. The exponent of [[Power-law scaling of the test loss|the power law]] is therefore one in the dataset size and in the width, and one half in the parameter count of a deep network.
- The regime is the one in which the exponent is predicted to be universal: [[bahri2024explaining]] measure the dataset-size and width exponents as one across architectures, datasets, batch sizes and losses (Section 3.2).
- It is opposed to [[Resolution-limited scaling]], in which the exponent is set by the data and is not one.
