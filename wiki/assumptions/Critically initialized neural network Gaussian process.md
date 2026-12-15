---
type: assumption
summary: The prior over the classifier's latent function is a critically initialized neural network Gaussian process with two hidden layers and categorical softmax likelihood.
axis: initialization
source: "[[adlam2020cold]]"
locator: "Section 2, Equation (1)"
uses: ["[[Neural network Gaussian process (definition)]]"]
review: draft
---

The latent function $f$ of the classifier is drawn from a critically initialized neural network Gaussian process with two hidden layers, with mean zero and a covariance kernel $K$, and the label $y$ given $f(x)$ is categorical with probabilities given by the softmax of $f(x)$.

```quote
where $f$ is a GP with mean 0 and kernel $K$ defined above.

[...]

We use a “critically initialized” NNGP with two hidden layers.
```

## Remarks

- The source obtains the kernel $K$ with the Neural Tangents library (Section 2).
- This is the infinite-width limit of a fully connected network; see [[Neural network Gaussian process]].
