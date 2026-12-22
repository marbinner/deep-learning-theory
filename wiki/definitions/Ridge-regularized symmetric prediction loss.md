---
type: definition
kind: object
summary: The squared error of predicting the embedding of each of two views from the other by one matrix, with ridge penalties on the matrix and on the size of both embeddings.
axis: objective
source: "[[arbel2026peira]]"
locator: "Equations (1), (2) and (5)"
review: draft
---

For two encoders $U$ and $V$ and a predictor $P$ ([[Square-integrable encoders with a linear predictor]]), the **ridge-regularized symmetric prediction loss** with penalty $\lambda > 0$ is

$$\mathcal{L}(P, U, V) = \mathcal{L}_{1}(P, U, V) + \mathcal{L}_{2}(P, U, V) + \frac{\lambda}{2}\lVert P \rVert_{\mathrm{F}}^2 ,$$

with one term for each direction of prediction,

$$\mathcal{L}_1 = \frac12 \mathbb{E}\lVert P\,U(x_1) - V(x_2) \rVert^2 + \frac{\lambda}{2}\mathbb{E}\lVert U(x_1)\rVert^2 , \qquad \mathcal{L}_2 = \frac12 \mathbb{E}\lVert P\,V(x_2) - U(x_1) \rVert^2 + \frac{\lambda}{2}\mathbb{E}\lVert V(x_2)\rVert^2 .$$

For fixed encoders the minimization over $P$ is a ridge regression. It depends on the encoders through two symmetric $m \times m$ matrices, the second moment of the embeddings within a view and that across the views,

$$C_{\mathrm{in}} = \mathbb{E}\bigl[U U^\top + V V^\top\bigr], \qquad C_{\mathrm{cross}} = \mathbb{E}\bigl[V U^\top + U V^\top\bigr], \qquad P = C_{\mathrm{cross}} \bigl(C_{\mathrm{in}} + \lambda I\bigr)^{-1} .$$

```quote
[...] objective which involves a linear prediction operator $P:\mathbb{R}^{k}\rightarrow\mathbb{R}^{k}$ represented as a $k\times k$ matrix [...] $\mathcal{P}_{U\triangleright V}$ and $\mathcal{P}_{V\triangleright U}$ are directed objectives encouraging $P$ to linearly predict one encoded view from the other. [...] where the matrix $\Sigma_{U,V}$ measures shared cross-view signal, while $N_{U,V}$ measures within-view variability.
```

> [!notation]
> - $\mathcal{L}_1$ — the part of the loss in which the embedding of the first view predicts that of the second, with the penalty on $U$.
> - $\mathcal{L}_2$ — the part of the loss in which the embedding of the second view predicts that of the first, with the penalty on $V$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.
> - $C_{\mathrm{in}}$ — the sum of the second moments of the two embeddings, an $m \times m$ matrix.
> - $C_{\mathrm{cross}}$ — the symmetrized second moment of the one embedding with the other, an $m \times m$ matrix.

## Remarks

- The same strength $\lambda$ stands in front of all three penalties. The penalty on the encoders is on the size of their outputs, and not on the weights of a network.
- The smallest value is not a good representation by itself: $U = V = 0$ and $P = 0$ make the loss zero. What is learned depends on how the loss is used, as with the [[Stop-gradient prediction loss]].
- The source calls the two matrices signal and noise and writes them `Σ_{U,V}` and `N_{U,V}`. Both are second moments and not covariances: the means are not subtracted.
