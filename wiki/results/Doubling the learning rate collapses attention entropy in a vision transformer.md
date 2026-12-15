---
type: result
summary: In a ViT-B/16 trained on ImageNet-1k with the DeiT recipe, doubling the learning rate makes all attention entropy collapse to near zero and the training diverge.
rigor: empirical
provenance: published
source: "[[zhai2023stabilizing]]"
locator: "Figure 1 and Section 1"
assumes: ["[[ImageNet]]", "[[Cross-entropy loss]]", "[[AdamW]]", "[[Truncated normal initialization with standard deviation 0.02]]"]
shows: ["[[Attention concentration]]"]
about: ["[[Training dynamics of attention]]", "[[Collapse of attention entropy]]"]
architectures: ["[[Transformers]]"]
review: draft
---

A ViT-B/16 vision transformer is trained on [[ImageNet|ImageNet-1k]] with the DeiT recipe, which uses [[AdamW]] on the [[cross-entropy loss]]. When the learning rate is doubled, from $5\times10^{-4}$ to $1\times10^{-3}$, all attention entropy collapses to near zero and the training diverges.

```quote
Increasing the learning rate easily causes attention entropy collapse and training divergence. Left: baseline Vision Transformer with default hyperparameters from Touvron et al. (2021); right: $2\times$ learning rate ($5\times 10^{-4}\mapsto 1\times 10^{-3})$. [...] When doubling the default learning rate, all attention entropy collapses to near zero and training diverges.
```

## Method

Empirical. The source trains a ViT-B/16 on ImageNet-1k with the supervised DeiT recipe of Touvron et al. (2021), whose hyperparameters its Appendix H lists: AdamW with $\beta_1=0.9$ and $\beta_2=0.95$, weight initialization from a truncated normal with standard deviation 0.02, batch size 1024, 300 epochs and a learning rate of $5\times10^{-4}$ with 5 warm-up epochs. Figure 1 compares the default learning rate with the doubled rate; the attention entropy is averaged over query positions, heads and examples.

## Remarks

- The observation is a correlation that the paper probes with a separate intervention on a MAE-recipe ViT-B/16: reducing the attention temperature by a factor of ten at a chosen epoch drops the entropy, and the training becomes unstable when the intervention happens during warm-up (its Figure 2).
- The statement does not say that low attention entropy causes the divergence; the paper's own later wording is that the two appear together.
- The result is about the training loss and the attention entropy of a vision transformer on an image-classification task, not about language models.