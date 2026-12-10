---
type: assumption
summary: Fully connected weights are drawn independently from a truncated Gaussian with scale 1/√w, their biases are zero, convolutional and LSTM layers use Keras 2.3.0 defaults, and every run uses the same distribution.
axis: initialization
source: "[[mingard2021sgd]]"
locator: "Appendix A.1.1"
review: draft
---

Every weight of a fully connected layer is drawn independently from a Gaussian distribution truncated to a bounded interval around zero, with scale $\sigma_{w} = 1/\sqrt{w}$ where $w$ is the width of the layer, and its biases are set to zero ($\sigma_{b} = 0$). The convolutional and LSTM layers use the default initialization of Keras 2.3.0. The same distribution is used for every run of an experiment. The truncation keeps the initial parameters in a bounded region, so that every weight has a finite value and the initialization has a density with respect to Lebesgue measure.

```quote
We also need to pick an initial parameter distribution $\tilde{P}_{par}(\theta)$ which we take to be from a truncated i.i.d. Gaussian distribution (the distribution from which the DNN $\mathcal{N}$ is randomly initialised, see Equation 3). [...] For fully-connected layers we used $\sigma_{b}=0$ and $\sigma_{w}=1/\sqrt{w}$ where $w$ is the width of the layer. For convolutional and LSTM layers we used the default initialisation provided by Keras
```

## Remarks

- The scales are those of the source's experiments: the fully connected layers draw weights with $\sigma_{w} = 1/\sqrt{w}$ and set biases to zero, and the convolutional and LSTM layers inherit the Keras defaults (Appendix A.1.1).
- The truncation is not the point of the condition; it makes the prior a probability distribution over a bounded set, which the definition of the volume of a function uses.
