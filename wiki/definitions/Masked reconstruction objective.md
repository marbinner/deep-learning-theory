---
type: definition
kind: object
summary: "The objective that trains an encoder-decoder to predict masked entries of an input from the visible entries by squared error."
axis: [objective, target]
source: "[[kong2023understanding]]"
locator: "Section 2.2, Eq. (2)"
review: draft
---

The **masked reconstruction objective** trains an encoder $E$ and decoder $D$ to reconstruct the masked part of an input from its visible part. A mask selects a subset of the minimal units of an input, such as pixel patches or coordinates; the encoder reads only the visible units and the decoder predicts the hidden units. With mask sampled from a distribution over masks and the masked part of the input, the objective is

$$L(E,D)=\mathbb{E}_{\text{mask},\text{input},\text{auxiliary}}\left[\left\lVert D_{\text{mask}}\bigl(E(\text{visible input}),\text{auxiliary}\bigr)-\text{masked input}\right\rVert^2\right],$$

the squared reconstruction error on the masked units, averaged over masks and inputs.

```quote
As a canonical method of masking-reconstruction learning, MAE [22] randomly masks a subset of pixel patches in the original image and then reconstructs the masked patches from the encoded representation of the visible part. More formally, we formulate the MAE training as follows. Mask sampling: random masks $\mathbf{m}$ are sampled from a distribution $p_{\mathbf{m}}$ which is parameterized by the masking ratio $r$ (i.e., the ratio between the number of masked pixels and the number of all pixels) and patch size $s$ (i.e., the size of the minimal masking unit). [...] With the notation above, the MAE training objective can be expressed as follows: $\displaystyle L(E,D):={\mathbb{E}}_{\mathbf{m},\mathbf{x},\hat{\mathbf{s}}_{\mathbf{m}}}\left[\left\lVert D_{\mathbf{m}}\left(E_{\mathbf{m}^{c}}(\mathbf{x}_{\mathbf{m}^{c}}),\hat{\mathbf{s}}_{\mathbf{m}}\right)-\mathbf{x}_{\mathbf{m}}\right\rVert^{2}\right].$
```

> [!notation]
> - $E$ — the encoder, mapping the visible part of an input to a latent representation.
> - $D$ — the decoder, mapping a latent representation and auxiliary mask information to the masked part.
> - $\mathbb{E}_{\text{mask},\text{input},\text{auxiliary}}$ — expectation over the mask, the input and the auxiliary mask information such as positional embeddings and mask tokens.

## Remarks

- In the source the auxiliary variables `\hat{\mathbf{s}}_{\mathbf{m}}` are positional embeddings and mask tokens; the source treats them as random variables in the analysis although they are deterministic in the implementation.
- [[Masked language modelling]] is a different objective on a discrete vocabulary; this objective predicts continuous masked input entries, as in [[he2022masked]] and [[medinamoreira2026hidden]].
