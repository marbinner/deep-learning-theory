---
type: result
summary: "Under invertibility of the masked-autoencoder encoder and decoder, the encoder trained with the masked reconstruction objective recovers the shared latent variables of a hierarchical model up to a one-to-one map."
rigor: proved
kind: theorem
provenance: published
source: "[[kong2023understanding]]"
locator: "Theorem 2, Section 2.3"
assumes: ["[[Hierarchical latent variable data-generating process]]", "[[Invertible masked-autoencoder encoder and decoder]]", "[[Masked reconstruction objective]]", "[[Exact minimizer of the training objective]]"]
independent-of: [initialization, regime]
shows: []
uses: []
review: draft
---

Under the [[Hierarchical latent variable data-generating process]], the [[Invertible masked-autoencoder encoder and decoder]] condition, and the [[Masked reconstruction objective]], at an [[Exact minimizer of the training objective|exact global minimizer]] of the objective, fix a mask $\mathcal{M}$. Given the dimensions of the shared latent set $c$ and of the mask-specific variable $s_{\mathcal{M}}$, the encoder $E_{\overline{\mathcal{M}}}$ recovers all information of $c$: there exists a one-to-one mapping $h$ such that

$$h(c)=\hat c,$$

where $\hat c=E_{\overline{\mathcal{M}}}(\text{visible input})$ is the encoder output.

```quote
(Identifiability of $\mathbf{c}$): For each mask $\mathbf{m}$, given the dimensions $(d_{\mathbf{c}},d_{\mathbf{s}_{\mathbf{m}}})$ the encoder function $E_{\mathbf{m}^{c}}(\cdot)$ recovers all information of $\mathbf{c}$ located in Theorem 1, i.e., there exists a one-to-one mapping $h$, s.t., $h(\mathbf{c})=\hat{\mathbf{c}}$.
```

> [!notation]
> - $c$ — the minimal set of latent variable blocks shared by the masked and visible parts.
> - $E_{\overline{\mathcal{M}}}$ — the encoder mapping the visible input to the estimated shared representation.
> - $\hat c$ — the encoder output, the estimated shared latent variable.
> - $h$ — the one-to-one mapping between the true shared latent variables and the encoder output.
> - $s_{\mathcal{M}}$ — the information specific to the masked part of the hierarchical model.

## Proof

Proved in Appendix B of [[kong2023understanding]] by first proving a block-identifiability theorem (Theorem 3) for the generating process with shared variable $c$ and two part-specific variables, and then checking that an optimal masked-autoencoder encoder-decoder pair under the invertibility condition matches the joint distribution of the masked and visible parts, so the one-to-one mapping follows.

## Remarks

- This is an identifiability statement about the exact optimum of the population objective under the strong invertibility condition of [[Invertible masked-autoencoder encoder and decoder]]; it does not assert that gradient-trained finite networks satisfy that condition.
- The injected mask tokens and positional embeddings enter the decoder as auxiliary mask variables; the theorem is about the information recovered by the encoder, not about the decoder alone.
