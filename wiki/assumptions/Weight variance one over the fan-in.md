---
type: assumption
summary: Every weight is drawn independently with variance one over the number of inputs it multiplies, so that the variance of the layer's output does not change with the width of the layer.
axis: initialization
source: "[[wortsman2023small]]"
locator: "Section 2.1"
review: draft
---

The parameters are initialized so that every weight has variance one over the number of inputs it multiplies: a weight matrix of a layer with $m_{l-1}$ inputs has entries of variance $1/m_{l-1}$, and an embedding of dimension $d$ has entries of variance $1/d$. The distribution may be Gaussian or truncated Gaussian; the condition fixes the variance and not the shape.

```quote
The embedding initialization is the default in Flax, which is normally distributed with standard deviation $1/\sqrt{d}$. The remainder of the weights are initialized with a truncated normal distribution with inverse root fan-in standard deviation [18].
```


## Remarks

- The condition is the variance scaling and not the distribution. [[cohen2022adaptive]] uses the same variance with a different shape, weights of variance one over the fan-in and biases set to zero, and the two papers' networks meet it in the same way.
- It is not [[Gaussian initialization of a fully connected network]], which fixes the distribution and the bias as well; a statement that holds for either shape assumes this note and not that one.
- It is not [[NTK parameterization]], which fixes the variance of the initialization together with the scaling of the learning rate and of the output.
