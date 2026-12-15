---
type: assumption
summary: The network is trained with the L2 loss on its outputs, and the weights are initialized so that the output of the network at initialization is close to zero.
axis: objective
source: "[[tancik2020fourier]]"
locator: "Section 3"
review: draft
---

The network is trained with the L2 loss, the squared difference between its output and the label, and the weights are initialized so that the output of the network at initialization is close to zero. This is the setup under which [[tancik2020fourier]] approximate the output of a trained network by the linear dynamics of the neural tangent kernel, their Equation (3).

```quote
We consider a network trained with an L2 loss and a learning rate $\eta$, where the network’s weights are initialized such that the output of the network at initialization is close to zero.
```

## Remarks

- The source states the L2 loss and the near-zero initialization together as what it considers, and gives its linear-dynamics approximation of the training output (their Equation 3) under the asymptotic conditions of Lee et al. [20]; it does not say what its linearization needs beyond those conditions.
- The source writes "L2 loss" for the squared-error loss; this wiki calls it the [[Squared loss]]. The condition is not an explicit penalty: the L2 is the loss itself.
- The learning rate $\eta$ that the sentence also names is a constant of the run, not a condition on it; the approximation of the source holds for the learning rate and the asymptotic width and learning-rate limits it states, which are the conditions of the results that use this one.
