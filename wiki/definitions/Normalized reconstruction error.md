---
type: definition
kind: quantity
summary: The mean squared error of a sparse autoencoder's reconstruction, divided by the error of always predicting the mean activation vector.
source: "[[gao2024scaling]]"
locator: "Section 2.1"
review: draft
---

The **normalized reconstruction error** $\mathrm{MSE}$ of a sparse autoencoder on activation vectors $x$ is its mean squared reconstruction error divided by the mean squared error of always predicting the mean activation vector. That is,

$$\mathrm{MSE} = \frac{\mathbb{E}\lVert x - \hat x \rVert^2}{\mathbb{E}\lVert x - \bar x \rVert^2} ,$$

where $\hat x$ is the reconstruction of the autoencoder and $\bar x$ is the mean of the activation vectors. The inputs are normalized to unit norm before the error is computed, and a value of zero is a perfect reconstruction. The source writes the error as `MSE` and, in the scaling law, as `L`.

```quote
We subtract the mean over the $d_{\text{model}}$ dimension and normalize to all inputs to unit norm, prior to passing to the autoencoder (or computing reconstruction errors). [...] Evaluation: After training, we evaluate autoencoders on sparsity L0, and reconstruction mean-squared error (MSE). We report a normalized version of all MSE numbers, where we divide by a baseline reconstruction error of always predicting the mean activations.
```

> [!notation]
> - $\mathrm{MSE}$ — the normalized reconstruction error of a sparse autoencoder.

## Remarks

The denominator is the error of the baseline that predicts the mean of the activations, so the quantity says how much better the autoencoder reconstructs than that baseline, relative to it. It is a quantity of the autoencoder and of the activation distribution, and not a part of the setup of either.