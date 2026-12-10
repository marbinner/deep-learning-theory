---
type: assumption
summary: The random networks of the experiment are trained by RMSProp as well as by stochastic gradient descent.
axis: algorithm
source: "[[schoenholz2017deep]]"
locator: "Section 5"
review: draft
---

The random networks of the experiment are trained by RMSProp, alongside the runs trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]].

```quote
We train these networks using Stochastic Gradient Descent (SGD) and RMSProp on MNIST and CIFAR10.
```

## Remarks

- The source gives the learning rate of the RMSProp runs, $10^{-5}$, in the same paragraph; the results that were observed with it state it.
- The source does not write out the RMSProp update, and the wiki has no note for the algorithm itself; this note records only that the runs were made with it.
