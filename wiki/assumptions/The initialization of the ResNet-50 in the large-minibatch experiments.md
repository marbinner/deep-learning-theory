---
type: assumption
summary: The convolutional layers use the He-normal initialization, the last layer a zero-mean Gaussian of standard deviation 0.01, and the last batch-norm scaling coefficient is zero.
axis: initialization
source: "[[goyal2017accurate]]"
locator: "Section 5.1"
review: draft
---

The convolutional layers are initialized with the He-normal scheme of the source's reference [15], the 1000-way last layer by drawing weights from a zero-mean Gaussian with standard deviation 0.01, and the batch-norm scaling coefficient is 1 except in the last batch-norm layer of each residual block, where it is 0.

```quote
We adopt the initialization of [15] for all convolutional layers. The 1000-way fully-connected layer is initialized by drawing weights from a zero-mean Gaussian with standard deviation of 0.01. [...] For BN layers, the learnable scaling coefficient $\gamma$ is initialized to be 1, except for each residual block's last BN where $\gamma$ is initialized to be 0.
```

## Remarks

- The source sets the last batch-norm coefficient of each residual block to zero so that the forward and backward signal initially propagates through the identity shortcut, which it says eases optimization at the start of training.
- The source says a small minibatch is not sensitive to initialization because of batch normalization, but a substantially large one is (Section 5.1).
