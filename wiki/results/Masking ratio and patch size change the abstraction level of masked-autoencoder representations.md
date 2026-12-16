---
type: result
summary: "In ImageNet-1K masked-autoencoder pretraining with ViT-Base, moderate masking ratios up to 0.75 and larger patch sizes produce high-level representations, while extreme ratios expose low-level pixel information and hurt linear probing."
rigor: empirical
provenance: published
source: "[[kong2023understanding]]"
locator: "Sections 3.1, 3.3 and Appendix C"
assumes: ["[[ImageNet]]", "[[Masked reconstruction objective]]", "[[Glorot initialization]]", "[[AdamW]]"]
unreported: []
shows: []
uses: ["[[Masking ratio]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In masked-autoencoder pretraining on [[ImageNet|ImageNet-1K]] with a ViT-Base [[Transformers|transformer]], following the original [[he2022masked|MAE]] recipe for 800 epochs, the masking ratio $r$ ([[Masking ratio]]) and patch size determine the abstraction level of the learned representation.

- **Masking ratio.** Fixing the vision-transformer patch size at 8 and varying the masking ratio $r$ over $\{0.1,0.25,0.5,0.75,0.9\}$ with masking patch size 16, reconstruction metrics on unmasked validation images show that for $r$ from $0.1$ to $0.75$ larger masking ratios produce higher structural similarity (SSIM and FSIM), while the extreme ratio $0.9$ captures more low-level pixel information (higher PSNR and lower MSE) and lower structural similarity; lower ratios also capture more low-level information. In linear probing on ImageNet-1K, top-1 accuracy increases steadily up to $r=0.75$ and falls at $r=0.9$.
- **Patch size.** Fixing $r=0.75$ and varying the masking patch size over $\{8,16,32\}$, larger patch sizes produce reconstructions with higher structural similarity, and linear-probing accuracy rises from 8 to 16 then falls significantly at 32.

```quote
From the first row, varying masking ratios from $0.1$ to $0.75$, higher masking ratios produce reconstructions with higher structural information similarities with the original image (higher SSIM and FSIM), but the model trained with the extremely high ratio 0.9 captures more low-level information (higher PSNR and higher negative MSE). On the other hand, lower masking ratios tend to reconstruct images that capture low-level information better. From the second row, larger patch sizes produce image reconstructions that capture high-level similarities better, while smaller patch sizes have low-level metrics. The empirical observations validate our insight from Section 2.3: higher masking ratios and patch sizes capture high-level structural information better, but extreme masking ratios (both low and high) capture less high-level and more low-level information. [...] For different masking ratios, similar to the observation in [22], the accuracy increases steadily until the masking ratio reaches the sweet point of 0.75. An extremely large masking ratio (0.9) hurts performance. For different patch sizes, which are not shown in [22], we observe that the accuracy increases first from 8 to 16, then decreases significantly when the patch size is 32.
```

## Method

Appendix C of [[kong2023understanding]] gives the setup: masked-autoencoder pretraining on ImageNet-1K with a ViT-Base encoder and a lightweight MAE decoder, one model per masking-ratio and patch-size pair, 800 epochs on TPU, and the original [[he2022masked|MAE]] implementation and linear-probing protocol, including [[AdamW]], [[Glorot initialization|Xavier uniform initialization]] and random resized cropping. Reconstruction metrics (SSIM, FSIM, MSE and PSNR) are computed on ImageNet-1K validation images with the pretrained encoder and decoder unmasked and frozen; linear probing trains a supervised classifier on frozen encoder features.

## Remarks

- The empirical study uses one architecture (ViT-Base), one pretraining dataset (ImageNet-1K) and one pretraining recipe; it does not show that the same ordering holds for other architectures, datasets or training budgets.
- Linear probing and reconstruction quality disagree at the extreme high ratio $0.9$: pixel-level reconstruction improves while structural similarity and downstream accuracy worsen, so a lower reconstruction error does not imply more high-level representation.
