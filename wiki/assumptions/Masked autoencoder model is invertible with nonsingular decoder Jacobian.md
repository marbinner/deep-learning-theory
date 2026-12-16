---
type: assumption
summary: "For every mask the decoder has a non-singular Jacobian almost everywhere, the encoder is a slice of an invertible map, and together they form an invertible mapping to the input."
axis: architecture
source: "[[kong2023understanding]]"
locator: "Assumption 2"
review: draft
---

For every mask $\mathbf{m}$, the masked autoencoder's decoder $D_{\mathbf{m}}(\hat{\mathbf{c}}, \hat{\mathbf{s}}_{\mathbf{m}})$ has a non-singular Jacobian matrix almost everywhere, and there is an invertible function $\tilde g_{\mathbf{m}^c}$ such that the encoder is its first $d_{\mathbf{c}}$ coordinates,

$$E_{\mathbf{m}^c}(\cdot) = \left[\tilde g_{\mathbf{m}^c}^{-1}(\cdot)\right]_{1:d_{\mathbf{c}}}.$$

Moreover, $(D_{\mathbf{m}}, \tilde g_{\mathbf{m}^c})$ forms an invertible mapping between $(\hat{\mathbf{c}}, \hat{\mathbf{s}}_{\mathbf{m}}, \hat{\mathbf{s}}_{\mathbf{m}^c})$ and $(\mathbf{x}_{\mathbf{m}}, \mathbf{x}_{\mathbf{m}^c})$.

```quote
(MAE model): For any mask $\mathbf{m}$, the MAE decoder $D_{\mathbf{m}}(\hat{\mathbf{c}},\hat{\mathbf{s}}_{\mathbf{m}})$ has a non-singular Jacobian matrix almost anywhere, and there exists an invertible function $\tilde{g}_{\mathbf{m}^{c}}(\cdot)$ such that MAE encoder $E_{\mathbf{m}^{c}}(\cdot)=[\tilde{g}_{\mathbf{m}^{c}}^{-1}(\cdot)]_{1:d_{c}}$ where $[\cdot]_{1:d_{c}}$ denotes the dimensions corresponding to $\mathbf{c}$.
Moreover, $(D_{\mathbf{m}},\tilde{g}_{\mathbf{m}^{c}})$ forms an invertible mapping between $(\hat{\mathbf{c}},\hat{\mathbf{s}}_{\mathbf{m}},\hat{\mathbf{s}}_{\mathbf{m}^{c}})$ and $(\mathbf{x}_{\mathbf{m}},\mathbf{x}_{\mathbf{m}^{c}})$
```

> [!notation]
> - $\mathbf{m}$ — the mask index set.
> - $D_{\mathbf{m}}$ — the decoder for mask $\mathbf{m}$.
> - $E_{\mathbf{m}^c}$ — the encoder taking the visible (unmasked) part.
> - $\hat{\mathbf{c}}$ — the encoder output, the estimate of the shared latent variables.
> - $\hat{\mathbf{s}}$ — the auxiliary variables; $\hat{\mathbf{s}}_{\mathbf{m}}$ is the mask-side decoder input and $\hat{\mathbf{s}}_{\mathbf{m}^c}$ its visible-side counterpart.
> - $\tilde g_{\mathbf{m}^c}$ — the invertible function whose first coordinates corresponding to $\mathbf{c}$ give the encoder.
> - $\mathbf{x}$ — the input; $\mathbf{x}_{\mathbf{m}}$ is its masked part and $\mathbf{x}_{\mathbf{m}^c}$ its visible part.
> - $\mathbf{c}$ — the shared latent variables.
> - $c$ — a coordinate index of the shared latent variables, used in the source's dimensions.

## Remarks
