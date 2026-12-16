---
type: definition
kind: object
summary: "A discrete-time token update in which an attention vector scaled by the inverse square root of the depth is added to each token and the result is normalized to the sphere."
axis: architecture
source: "[[fedorov2026clustering]]"
locator: "Section 3.4, Eq. (4)"
review: draft
---

The **diffusion-scaled residual token update with RMS normalization** is the discrete-time dynamics of $N$ tokens $x_i^{(l)} \in \mathbb{S}^{d-1}$, for layers $l = 0, 1, \dots$, given by

$$x_i^{(l+1)} = \frac{x_i^{(l)} + \frac{1}{\sqrt{L}}\,V^{(l+1)}\,\mathsf{A}_{\beta}\bigl(x_i^{(l)}, D^{(l)}\bigr)}{\left\lVert x_i^{(l)} + \frac{1}{\sqrt{L}}\,V^{(l+1)}\,\mathsf{A}_{\beta}\bigl(x_i^{(l)}, D^{(l)}\bigr) \right\rVert}, \qquad i = 1, \dots, N,$$

where $D^{(l)} = (x_1^{(l)}, \dots, x_N^{(l)})$ is the configuration after $l$ layers, $L$ is the depth, $V^{(l+1)}$ is the value matrix of layer $l+1$, and $\mathsf{A}_\beta$ is either the softmax or the unnormalized self-attention map. The denominator is token-wise RMS normalization, which keeps each token on the unit sphere. Feed-forward layers are omitted.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $D^{(l)}$ — the configuration of all tokens after $l$ layers.
> - $V^{(l)}$ — the value matrix of layer $l$.
> - $\mathsf{A}_\beta$ — the attention map, either the softmax or the unnormalized version.
> - $\beta$ — the inverse temperature of the self-attention: the scale of the inner products in the softmax weights.

```quote
### 3.4 Deep Stochastic Transformer Model

The complete discrete-time model studied in this work integrates the three architectural elements introduced above:
Attention mechanism $\mathsf{A}_{\beta}$ (Section 3.1),
Diffusion-scaled residual connection (Section 3.2),
Token-wise RMS normalization (Section 3.3).
Arranged as shown in Fig. 5,

$$X^{i}_{n+1}=\frac{X^{i}_{n}+\tfrac{1}{\sqrt{L}}V_{n+1}\,\mathsf{A}_{\beta}(X^{i}_{n},\bm{X}_{n})}{\left\|X^{i}_{n}+\tfrac{1}{\sqrt{L}}V_{n+1}\,\mathsf{A}_{\beta}(X^{i}_{n},\bm{X}_{n})\right\|},n\in\mathbb{N}_{0},$$

(4)

where $\bm{X}_{n}=(X^{1}_{n},\dots,X^{N}_{n})\in(\mathbb{R}^{d})^{N},$ $\mathsf{A}_{\beta}\in\{\mathsf{A}_{\beta}^{\mathrm{S}},\mathsf{A}_{\beta}^{\mathrm{U}}\}$ and $\{V_{n}\}_{n\geqslant 0}\subset\mathbb{R}^{d\times d}$ is a sequence of Value matrices, such that:
```

## Remarks

- The factor $1/\sqrt{L}$ is the diffusion scaling of the residual connection: it makes the accumulated noise over $L$ layers have a nontrivial limit as $L \to \infty$ ([[fedorov2026clustering]]).
- The update omits position-wise feed-forward blocks, which act independently on each token and do not contribute to inter-token coupling; the key and query matrices are fixed while the value matrices are random under [[Independent bounded value matrices]].
