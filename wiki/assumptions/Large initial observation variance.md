---
type: assumption
summary: "In a deep Gaussian variational autoencoder, the Gaussian observation variance is large at initialization, and the source also varies its fixed value and its initial value."
axis: initialization
source: "[[lucas2019dont]]"
locator: "Section 6.2"
review: draft
---

In a [[Deep Gaussian variational autoencoder|deep Gaussian variational autoencoder]], the observation variance of the Gaussian decoder is set to a large value at initialization. The source trains with different fixed values of the observation variance and, when the variance is learned, varies its initial value.

```quote
We observed that for large choices of $\sigma^{2}$ initialization the variational distribution matches the prior closely. This was true even when $\sigma^{2}$ is learned — suggesting that local optima may contribute to posterior collapse in deep VAEs.
```

## Remarks

- The source uses the same varied initializations for deep convolutional VAEs on CelebA and reports that the model is sensitive to the initialization of the observation noise in the number of collapsed dimensions ([[lucas2019dont]], Section 6.2).
- The assumption fixes the initialization of the observation variance; the network weights, optimizer and data are those of the result that cites it.
