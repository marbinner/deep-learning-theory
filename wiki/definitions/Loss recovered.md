---
type: definition
kind: quantity
summary: The share of the gap between the loss after zero ablation and the model's original loss that a sparse autoencoder's reconstruction recovers.
source: "[[karvonen2025saebench]]"
locator: "Section 3.2.1"
review: draft
---

Let a language model have cross-entropy loss $H_{\mathrm{orig}}$ on a token, and let $H_0$ be its loss when the activation $x$ at a chosen layer is replaced by zero. Let $H^\star$ be its loss when $x$ is replaced by the reconstruction $\hat x$ of a sparse autoencoder. The **loss recovered** is

$$\mathrm{LR} = \frac{H^\star - H_0}{H_{\mathrm{orig}} - H_0}.$$

A value of $1$ means that the reconstruction leaves the model's loss unchanged, and a value of $0$ means that the reconstruction is no better than replacing the activation by zero.

```quote
Reconstruction (fidelity) is quantified by mean squared error or the loss recovered score, which is defined as

$$\frac{(H^{*}-H_{0})}{(H_{\text{orig}}-H_{0})}$$

where $H_{\text{orig}}$ represents the cross-entropy loss of the model for next-token prediction, $H^{*}$ denotes the cross-entropy loss when substituting the model activation $x$ with its SAE reconstruction $\hat{x}$ during the forward pass, and $H_{0}$ is the cross-entropy loss resulting from zero-ablating $x$.
```

> [!notation]
> - $H_{\mathrm{orig}}$ — the cross-entropy loss of the language model on a token, before any intervention.
> - $H_0$ — the cross-entropy loss when the activation at the chosen layer is replaced by zero.
> - $H^\star$ — the cross-entropy loss when the activation is replaced by the autoencoder's reconstruction.
> - $\hat x$ — the reconstruction of the activation $x$ produced by the sparse autoencoder.
> - $\mathrm{LR}$ — the loss recovered.

## Remarks

The source writes the reconstruction loss as `H^{*}`; this page writes $H^\star$, following the wiki's mark for a value that would be best or true. The score is one of the two reconstruction measures that the source uses, the other being the mean squared error between $x$ and $\hat x$. Because the denominator is the gap from zero ablation, a score near $1$ does not mean that the reconstruction is close to the original loss in absolute terms: it means that it is close to the original relative to a baseline that may be far away.
