---
type: assumption
summary: The MNIST feedback-alignment experiment uses squared error, weight decay 10^-6 and learning rate 10^-3 for 60,000 training images.
axis: algorithm
source: "[[lillicrap2014random]]"
locator: "Methods Summary, Task (2)"
review: draft
---

The MNIST comparison trains on 60,000 images from the standard MNIST dataset, measures performance on a held-aside test set of 10,000 images, and uses a learning rate of $10^{-3}$ and weight decay of $10^{-6}$ for both backpropagation and feedback alignment.

```quote
The network was trained with 60,000 images from the standard MNIST dataset17, and performance was measured as the percentage of errors made on a held aside test set of 10,000 images.
Both algorithms used a learning rate of, $\eta=10^{-3}$, and weight decay, $\alpha=10^{-6}$.
Parameter updates were the same as those used in the linear case, but with $\Delta\mathbf{h}_{\mathrm{FA}}=(B\mathbf{e})\circ\boldsymbol{\sigma}^{\prime}$, where $\circ$ is element-wise multiplication and $\boldsymbol{\sigma}^{\prime}$ is the derivative of the output activations.
```

## Remarks

The source writes the learning rate as `\eta` and weight decay as `\alpha`. It stops training after the same number of iterations for all algorithms and simulations, chosen by observing when backpropagation began to overfit the test set.
