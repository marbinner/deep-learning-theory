---
type: assumption
summary: Training minimizes the expected squared Euclidean distance between the feature vector and its tied-weight autoencoder reconstruction.
axis: objective
source: "[[prieto2026from]]"
locator: "Section 2.2"
review: draft
---

Training minimizes the squared Euclidean distance between the feature vector and its reconstruction by the [[Tied-weight autoencoder]], averaged over the data distribution (and over the finite training sample when the model is trained on data). The source writes this objective for the rectified autoencoder as $\mathcal{L}_{\mathrm{ReLU-AE}}$ and for the linear baseline as $\mathcal{L}_{\mathrm{Linear-AE}}$.

```quote
We use the autoencoder setup for superposition introduced in Elhage et al. (2022), consisting of an encoder with weights $\mathbf{W}\in\mathbb{R}^{m\times V}$ and bias $\mathbf{b}\in\mathbb{R}^{V}$, where the input $\mathbf{f}\in\mathbb{R}^{V}$ is reconstructed using a ReLU AE with loss: $\mathcal{L}_{\mathrm{ReLU-AE}}(\mathbf{x},\mathbf{W},\mathbf{b})=||\mathbf{f}-\mathrm{ReLU}(\mathbf{W}^{T}\mathbf{W}\mathbf{f}+\mathbf{b})||_{2}^{2}$. We also use a Linear AE as a baseline with loss: $\mathcal{L}_{\mathrm{Linear-AE}}(\mathbf{f},\mathbf{W},\mathbf{b})=||\mathbf{f}-(\mathbf{W}^{T}\mathbf{W}\mathbf{f}+\mathbf{b})||_{2}^{2}$
```

> [!notation]
> - $\mathcal{L}_{\mathrm{ReLU-AE}}$ — the source's squared reconstruction loss of the rectified tied-weight autoencoder.
> - $\mathcal{L}_{\mathrm{Linear-AE}}$ — the source's squared reconstruction loss of the linear tied-weight autoencoder.

## Remarks

The source writes the loss as the squared norm of the residual vector for a feature vector; its experiments minimize the corresponding average over training samples. No feature-importance weights appear in this objective; unlike the toy model of [[elhage2022superposition]], all features enter the squared error with equal weight. The weight-decay condition, when present, is recorded separately as [[Weight decay on the tied weight matrix]].
