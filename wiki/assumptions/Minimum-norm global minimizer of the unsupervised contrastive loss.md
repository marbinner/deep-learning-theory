---
type: assumption
summary: "The predictor is the global minimizer of the unsupervised contrastive loss with the smallest Frobenius norm among all global minimizers."
axis: algorithm
source: "[[xue2023which]]"
locator: "Section 1 and Theorem 5.1"
review: draft
---

Among all global minimizers of the [[Unsupervised spectral contrastive loss]], the analysis selects the one that minimizes the Frobenius norm of its parameter vector; the source writes this minimum-norm minimizer as $\theta^{**}$.

```quote
In particular, we show that the minimum norm global minimizer of the unsupervised contrastive loss results in feature suppression, when the embedding dimensionality is small or when data augmentations preserve class-irrelevant features better than class-relevant features.
```

## Remarks

The minimum-norm minimizer is a closed-form selection among minimizers, not a theorem about the finite-time trajectory of gradient descent; the source uses it as a model of the simplicity bias of (S)GD and checks its predictions numerically. The theorem's conclusion compares it with other global minimizers.
