---
type: assumption
summary: "For every mask, the masked autoencoder decoder is locally invertible and the encoder is the first coordinates of the inverse of an invertible map whose combination with the decoder is invertible."
axis: architecture
source: "[[kong2023understanding]]"
locator: "Assumption 2, Section 2.3"
review: draft
---

For every mask $\mathcal{M}$ with visible complement $\overline{\mathcal{M}}$, the masked autoencoder decoder $D_{\mathcal{M}}$ has a nonsingular Jacobian matrix almost everywhere, and there is an invertible function $\tilde g_{\overline{\mathcal{M}}}$ such that the encoder $E_{\overline{\mathcal{M}}}$ is the first $q$ coordinates of $\tilde g_{\overline{\mathcal{M}}}^{-1}$. Moreover $(D_{\mathcal{M}},\tilde g_{\overline{\mathcal{M}}})$ forms an invertible mapping between the encoder output together with the auxiliary variables of the hidden and visible parts and the full observable input.

```quote
(MAE model): For any mask $\mathbf{m}$, the MAE decoder $D_{\mathbf{m}}(\hat{\mathbf{c}},\hat{\mathbf{s}}_{\mathbf{m}})$ has a non-singular Jacobian matrix almost anywhere, and there exists an invertible function $\tilde{g}_{\mathbf{m}^{c}}(\cdot)$ such that MAE encoder $E_{\mathbf{m}^{c}}(\cdot)=[\tilde{g}_{\mathbf{m}^{c}}^{-1}(\cdot)]_{1:d_{c}}$ where $[\cdot]_{1:d_{c}}$ denotes the dimensions corresponding to $\mathbf{c}$. Moreover, $(D_{\mathbf{m}},\tilde{g}_{\mathbf{m}^{c}})$ forms an invertible mapping between $(\hat{\mathbf{c}},\hat{\mathbf{s}}_{\mathbf{m}},\hat{\mathbf{s}}_{\mathbf{m}^{c}})$ and $(\mathbf{x}_{\mathbf{m}},\mathbf{x}_{\mathbf{m}^{c}})$
```

> [!notation]
> - $\mathcal{M}$ — the set of masked observable blocks; $\overline{\mathcal{M}}$ is its complement, the visible blocks.
> - $E_{\overline{\mathcal{M}}}$ — the encoder, mapping the visible part to the estimated shared representation.
> - $D_{\mathcal{M}}$ — the mask-conditioned decoder reconstructing the hidden part.
> - $\tilde g_{\overline{\mathcal{M}}}$ — an invertible function whose inverse has the encoder as its first $q$ coordinates.
> - $q$ — the dimension of the shared latent representation.
> - $\hat{\mathbf{s}}_{\mathcal{M}},\hat{\mathbf{s}}_{\overline{\mathcal{M}}}$ — the auxiliary mask variables of the hidden and visible parts, such as positional embeddings and mask tokens.

## Remarks

- The source says this permits the encoder to be a projection of a larger invertible mapping rather than invertible itself, and permits the decoder to be locally invertible in the shared representation rather than globally invertible.
- This is an architectural hypothesis on the exact masked autoencoder; it is not a condition satisfied by every finite network used in practice.
