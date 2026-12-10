---
type: assumption
summary: Every weight of the network is drawn from the uniform Xavier distribution, whose scale depends on the number of inputs and outputs of its layer.
axis: initialization
source: "[[nakkiran2019sgd]]"
locator: "Appendix B, Training procedure"
review: draft
---

Every weight of the network is drawn independently from the uniform Xavier distribution. The source calls it "Uniform Xavier" and cites the scheme of Glorot and Bengio; the scale of the distribution is set by the number of inputs and outputs of the layer.

```quote
We initialize the neural networks with Uniform Xavier [9]. We note that in all the experiments we use vanilla SGD without regularization (e.g. dropout) since we want to isolate and investigate purely the effect of the optimization algorithm.
```

## Remarks

The paper uses the same initialization in all of its experiments. It does not report a separate initialization for the linear classifiers it fits as reference models, which are trained by SGD on the training set.
