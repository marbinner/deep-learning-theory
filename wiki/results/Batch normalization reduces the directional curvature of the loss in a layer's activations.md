---
type: result
summary: For a layer followed by batch normalization, the curvature of the loss along its gradient in the pre-normalization activations is bounded by that of the unnormalized network, rescaled by the input variance and decreased by an additive term.
rigor: proved
kind: theorem
provenance: published
source: "[[santurkar2018how]]"
locator: "Theorem 4.2"
assumes: ["[[Batch normalization (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Normalization layers]]", "[[Loss landscape]]"]
review: draft
---

Let a network contain an arbitrary fully connected (linear) layer whose pre-normalization outputs over a mini-batch of size $B$ are $a_j \in \mathbb{R}^B$ for unit $j$, followed by [[Batch normalization (definition)|batch normalization]] with gain $\gamma_j$ and shift $\beta_j$ held constant, and let $\hat\sigma_j$ be the mini-batch standard deviation of the outputs. Let $\hat{\mathcal{L}}$ be the loss of this network. Let $\mathcal{L}$ be the loss of the same network with the normalization removed, so that both networks have the same weights and the same loss function. Write

$$v_j = \nabla_{a_j}\mathcal{L}, \qquad \hat v_j = \nabla_{a_j}\hat{\mathcal{L}}$$

for the gradients of the two losses with respect to the pre-normalization outputs of unit $j$, and

$$M_j = \frac{\partial^2 \mathcal{L}}{\partial a_j \partial a_j}, \qquad \hat M_j = \frac{\partial^2 \hat{\mathcal{L}}}{\partial a_j \partial a_j}$$

for the two Hessians with respect to those outputs. Then the quadratic form of the normalized loss Hessian along the normalized gradient is bounded by

$$\hat v_j^\top \hat M_j \hat v_j \le \frac{\gamma_j^2}{\hat\sigma_j^2}\left( \hat v_j^\top M_j \hat v_j - \frac{1}{B\gamma_j}\left\langle v_j, \hat a_j\right\rangle \lVert \hat v_j \rVert^2 \right),$$

where $\hat a_j$ is the batch-normalized output of unit $j$. The source calls this quadratic form the effective $\beta$-smoothness (the quadratic form of the loss Hessian) in the layer's activations.

```quote
Theorem 4.2 (The effect of BN to smoothness) . Let $\bm{\hat{g}_{j}}=\nabla_{\bm{y_{j}}}\mathcal{L}$ and $\bm{H}_{{jj}}=\frac{\partial\mathcal{L}}{\partial\bm{y_{j}}\partial\bm{y_{j}}}$ be the gradient and Hessian of the loss with respect to the layer outputs respectively. Then

$$\left(\nabla_{\bm{y_{j}}}\widehat{\mathcal{L}}\right)^{\top}\frac{\partial\widehat{\mathcal{L}}}{\partial\bm{y_{j}}\partial\bm{y_{j}}}\left(\nabla_{\bm{y_{j}}}\widehat{\mathcal{L}}\right)\leq\frac{\gamma^{2}}{\sigma^{2}}\left(\frac{\partial\widehat{\mathcal{L}}}{\partial\bm{y_{j}}}\right)^{\top}\bm{H}_{{jj}}\left(\frac{\partial\widehat{\mathcal{L}}}{\partial\bm{y_{j}}}\right)-\frac{\gamma}{m\sigma^{2}}\left\langle{\bm{\hat{g}_{j}}},{\bm{\hat{y}}_{j}}\right\rangle\left|\left|{\frac{\partial\widehat{\mathcal{L}}}{\partial\bm{y_{j}}}}\right|\right|^{2}$$
```

> [!notation]
> - $v_j$ — the gradient of the unnormalized loss with respect to the pre-normalization outputs of unit $j$ over the mini-batch.
> - $\hat v_j$ — the gradient of the normalized loss with respect to the pre-normalization outputs of unit $j$ over the mini-batch.
> - $M_j$ — the Hessian of the unnormalized loss with respect to the pre-normalization outputs of unit $j$.
> - $\hat M_j$ — the Hessian of the normalized loss with respect to the pre-normalization outputs of unit $j$.
> - $\beta$ — the smoothness exponent of the source's effective smoothness of the loss with respect to a layer's activations.

## Proof

In the source, Appendix C.2: the gradient of the normalized loss through the batch-normalization layer is substituted into the quadratic form of its Hessian, using the closed form of the gradient through the layer and the identities for the normalized outputs. The terms that are subtracted are the inner product of the unnormalized gradient with the normalized outputs, and the factor $\gamma_j^2$ is the square of the gain over the standard deviation.

## Remarks

- The source states the theorem using `m` for the mini-batch size, `y_j` for the pre-normalization outputs, `\hat y_j` for the normalized outputs, `\sigma` for their standard deviation and `\gamma` for the gain; this note writes $B$, $a_j$, $\hat a_j$, $\hat\sigma_j$ and $\gamma_j$, as in [[Batch normalization reduces the loss gradient in a layer's activations]]. Its `\hat g_j` is the gradient of the unnormalized loss, written $v_j$ here.
- The second inequality of the source replaces the first quadratic form by the same expression with $M_j$ applied to $v_j$ when $M_j$ preserves the relative norms of the gradient vectors; the note states the first inequality only.
- The theorem is a bound on one layer's activations, not on the Hessian in parameter space, and it does not by itself give a convergence rate. The source reads it as making the gradient direction more predictive, since the second-order term of the Taylor expansion along the step is reduced.
- The statement compares two networks with the same weights and loss function, one with the batch-normalization layer inserted and one without it, and holds for arbitrary layers after the normalized one. The gain and shift are held constant in the analysis.
