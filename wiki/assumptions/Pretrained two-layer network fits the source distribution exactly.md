---
type: assumption
summary: The pretrained parameters of a two-layer network attain zero population loss on the source distribution.
axis: target
source: "[[lee2022surgical]]"
locator: "Section 3.1, Theoretical setup"
review: draft
---

The pretrained parameters of a two-layer network attain the minimum source loss $L_{\mathrm{src}} = 0$, so the source labels are computed exactly by the pretrained network. Here $L_{\mathrm{src}}$ and $L_{\mathrm{trg}}$ are the population losses on the source and target distributions under the squared loss.

> [!notation]
> - $L_{\mathrm{src}}$ — the population squared loss on the source distribution.
> - $L_{\mathrm{trg}}$ — the population squared loss on the target distribution.

```quote
Recall that we first train on lots of source data—suppose this gives us pretrained parameters $\hat{v}_{\mathsf{src}},\hat{B}_{\mathsf{src}}$ which achieve minimum source loss: $L_{\mathsf{src}}(\hat{v}_{\mathsf{src}},\hat{B}_{\mathsf{src}})=0$.
```

## Remarks

- The source's setup writes the source labels as the output of its two-layer network with source parameters, and pretraining on source data returns parameters that minimize the source population loss to zero (Section 3.1).
- The population losses use the [[Squared loss|squared loss]] of the two-layer network's scalar output.
- This condition is used in [[First-layer tuning can fit an invertible input perturbation that last-layer tuning cannot]], [[Last-layer tuning can fit a scaled label that first-layer tuning cannot]], and [[First-layer tuning beats full fine-tuning with a small target sample under gradient flow]].
