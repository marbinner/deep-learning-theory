---
type: definition
kind: object
axis: architecture
summary: A two-layer autoencoder whose decoder is the transpose of its encoder, with a bias and either a linear or rectified output activation.
source: "[[prieto2026from]]"
locator: "Section 2.2 and Section 3.1"
review: draft
---

A **tied-weight autoencoder** has input dimension $d$, bottleneck $m<d$, weight matrix $E \in \mathbb{R}^{m \times d}$, output bias $\nu \in \mathbb{R}^d$, and activation $\varphi$ equal to the identity or the rectified linear activation. It maps a feature vector $x \in \mathbb{R}^d$ to the reconstruction

$$\hat x = \varphi(E^\top E x + \nu).$$

The direction of feature $j$ is the column $E_{\cdot,j}$ of $E$ in the $m$-dimensional latent space. The source calls the model with identity activation a linear autoencoder and the model with the rectified activation a ReLU autoencoder; both are trained to minimize the expected squared reconstruction error $\mathbb{E}\lVert \hat x - x \rVert^2$.

```quote
We use the autoencoder setup for superposition introduced in Elhage et al. (2022), consisting of an encoder with weights $\mathbf{W}\in\mathbb{R}^{m\times V}$ and bias $\mathbf{b}\in\mathbb{R}^{V}$, where the input $\mathbf{f}\in\mathbb{R}^{V}$ is reconstructed using a ReLU AE with loss: $\mathcal{L}_{\mathrm{ReLU-AE}}(\mathbf{x},\mathbf{W},\mathbf{b})=||\mathbf{f}-\mathrm{ReLU}(\mathbf{W}^{T}\mathbf{W}\mathbf{f}+\mathbf{b})||_{2}^{2}$. We also use a Linear AE as a baseline with loss: $\mathcal{L}_{\mathrm{Linear-AE}}(\mathbf{f},\mathbf{W},\mathbf{b})=||\mathbf{f}-(\mathbf{W}^{T}\mathbf{W}\mathbf{f}+\mathbf{b})||_{2}^{2}$
```

> [!notation]
> - $E$ — the encoder matrix of the autoencoder.
> - $\nu$ — the output bias vector of the model.
> - $\hat x$ — the reconstruction of the feature vector produced by the model.

## Remarks

- The source writes the encoder as `\mathbf{W}` and the bias as `\mathbf{b}`; this note writes them $E$ and $\nu$ because `W` is a layer's weight matrix and `b` a layer's bias in the wiki's general notation. The source's feature vector `\mathbf{f}` is the input $x$ here.
- The class generalizes the linear [[Linear autoencoder (definition)|linear autoencoder]] by tying the two layers and keeping the output bias; with the rectified activation it is the tied-weight form of the [[Superposition with a ReLU output model (definition)|ReLU output model]].
