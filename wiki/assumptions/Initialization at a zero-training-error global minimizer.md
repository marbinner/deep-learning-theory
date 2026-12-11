---
type: assumption
summary: Training starts at a global minimizer of the training loss at which every training example is classified correctly, so the initial model already has zero training error.
axis: initialization
implies: ["[[Initialization near a global minimizer]]"]
source: "[[damian2021label]]"
locator: "Section 4"
review: draft
---

The initial parameters are a global minimizer of the training loss in the sense of the source, at which the training error is zero: every training example is classified correctly, so the initial model has 100% training accuracy. The source calls such a starting point a zero training loss initialization. Training starts from that point and not from a random initialization.

```quote
In order to test the ability of SGD with label noise to escape poor global minimizers and converge to better minimizers, we initialize Algorithm 1 at global minimizers of the training loss which achieve $100\%$ training accuracy yet generalize poorly to the test set.
```

## Remarks

- The condition is the starting point of an experiment: the source looks for what label-noise SGD does to a zero-training-error solution that generalizes poorly.
- [[Interpolation of the training data]] says that the learned model fits the data; here the correct classification holds at initialization, before any step of label-noise SGD.
- The condition says nothing about the test accuracy of the starting point. The two starting points of the source have different test accuracies and both meet it.
- The source measures the training error by the accuracy on the training set, not by the value of the cross-entropy loss, which is positive at any finite parameter vector.