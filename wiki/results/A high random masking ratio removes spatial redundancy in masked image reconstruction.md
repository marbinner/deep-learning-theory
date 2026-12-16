---
type: result
summary: "In ImageNet-1K masked-autoencoder pretraining with a vision transformer, a high random masking ratio removes spatial redundancy so reconstruction cannot rely on nearby patches, and 75% is optimal."
rigor: empirical
provenance: published
source: "[[he2022masked]]"
locator: "Section 3 and Section 4.1, Figure 5; Appendix A.1"
assumes: ["[[ImageNet]]", "[[Masked reconstruction objective]]", "[[Glorot initialization]]", "[[AdamW]]"]
unreported: []
shows: []
uses: ["[[Masking ratio]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In masked-autoencoder pretraining on [[ImageNet|ImageNet-1K]] with a vision [[Transformers|transformer]], an image is divided into non-overlapping patches and a random subset of patches is masked uniformly without replacement. A high masking ratio $r$ ([[Masking ratio]]) largely eliminates spatial redundancy and creates a reconstruction task that cannot be easily solved by extrapolation from visible neighboring patches. On ImageNet-1K with ViT-L/16, the optimal ratio is $r=0.75$ for both linear probing and fine-tuning, and linear-probing accuracy rises steadily with the ratio up to that point, in contrast to the 15% typical of BERT; the paper reports an accuracy gap of up to about 20 percentage points between the low-ratio and peak linear-probing results.

```quote
Following ViT [16], we divide an image into regular non-overlapping patches. Then we sample a subset of patches and mask (i.e., remove) the remaining ones. Our sampling strategy is straightforward: we sample random patches without replacement, following a uniform distribution. [...] Random sampling with a high masking ratio (i.e., the ratio of removed patches) largely eliminates redundancy, thus creating a task that cannot be easily solved by extrapolation from visible neighboring patches (see Figures 2 – 4). [...] Figure 5 shows the influence of the masking ratio. The optimal ratios are surprisingly high. The ratio of 75% is good for both linear probing and fine-tuning. This behavior is in contrast with BERT [14], whose typical masking ratio is 15%.
```

## Method

Section 3 and Appendix A.1 of [[he2022masked]] describe the setting. MAE divides an image into patches, uniformly samples visible patches without replacement, encodes only the visible patches with a ViT encoder, and reconstructs masked pixels with a lightweight decoder; the reconstruction loss is computed on masked patches only. Figure 5 ablates the masking ratio with ViT-L/16 on ImageNet-1K, and Appendix A.1 Table 8 gives the default recipe: [[AdamW]] with base learning rate $1.5\times10^{-4}$, weight decay $0.05$, batch size 4096, cosine decay with 40 warmup epochs, random resized cropping and [[Glorot initialization|xavier_uniform]] initialization of the Transformer blocks.

## Remarks

- The statement that high masking creates a task not easily solved by extrapolating from nearby patches is the authors' interpretation of the reconstruction behavior and representation quality; the paper does not prove an optimal masking ratio for arbitrary data or architectures.
- For fine-tuning, the paper reports that a wide range of ratios from 40% to 80% works well, although linear probing is more sensitive and peaks at 75%.
- The paper also compares with BERT's 15% masking ratio as a contrast between image patches, which are spatially redundant, and text tokens, which are not.
