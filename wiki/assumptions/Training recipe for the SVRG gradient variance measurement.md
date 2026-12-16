---
type: assumption
summary: In the SVRG gradient-variance measurement, every method is trained with a batch size of 128, momentum 0.9, weight decay 0.0001, an initial step size of 0.1 decreased tenfold at epochs 150 and 220, and without-replacement data sampling.
axis: algorithm
source: "[[defazio2019ineffectiveness]]"
locator: "Section 3"
review: draft
---

The training recipe of the gradient-variance measurement of [[defazio2019ineffectiveness]] on [[CIFAR-10]] uses the same optimizer settings for all methods: a batch size of 128, momentum $0.9$, weight decay $0.0001$, an initial step size of $0.1$ with tenfold decreases at epochs 150 and 220, and without-replacement data sampling. [[Stochastic variance reduced gradient|SVRG]] and [[Stochastic gradient descent with momentum|SGD with momentum]] are compared under these settings.

```quote
An initial step size of 0.1 was used, with 10-fold
decreases at 150 and 220 epochs. A batch size of 128 with momentum
0.9 and weight decay 0.0001 was used for all methods. Without-replacement
data sampling was used.
```

## Remarks

- The source also states that the transform-locking and batch-norm-reset techniques described earlier were used to get the most favourable performance out of SVRG (Section 3).
