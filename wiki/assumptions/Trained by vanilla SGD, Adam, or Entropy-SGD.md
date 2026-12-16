---
type: assumption
summary: The networks are trained by vanilla stochastic gradient descent, Adam, or Entropy-SGD on the same training data and test set.
axis: algorithm
source: "[[zhang2021why]]"
locator: "Section 5.3"
review: draft
---

The source compares the flatness-generalization correlation for a network trained by vanilla stochastic gradient descent with the same network trained by Adam or by Entropy-SGD, with the standard default TensorFlow hyperparameters, on the same training sample and test set.

```quote
Given that we test the effect of changing the optimizer from the vanilla SGD we used in fig. 3. We use Adam [Kingma and Ba, 2014], and entropy-SGD [Chaudhari et al., 2019] which includes an explicit term to maximize the flatness. Both SGD variants show good optimization performance for the standard default Tensorflow hyperparameters we use.
```
