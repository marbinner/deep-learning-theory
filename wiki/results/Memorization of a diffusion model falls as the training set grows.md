---
type: result
summary: "An EDM diffusion model on CIFAR-10 has a memorization ratio of zero at 50,000 training images and above 90% at 1,000 training images after 40,000 epochs."
rigor: empirical
provenance: published
source: "[[gu2025memorization]]"
locator: "Section 2, Figure 1"
assumes: ["[[CIFAR-10]]", "[[Denoising score matching]]", "[[Adam]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Memorization of the training set]]"]
quantity: ["[[Memorization ratio]]"]
review: draft
---

Train an EDM diffusion model on subsets of [[CIFAR-10]], without data augmentation, with the DDPM++ U-Net denoiser of the source's basic setup (a U-Net with two residual blocks per resolution), by [[Denoising score matching]] with [[Adam]], for 40,000 epochs. At $n = 50{,}000$ training images the [[Memorization ratio|memorization ratio]] is zero throughout training. At $n = 20{,}000$ and $n = 10{,}000$ it remains close to zero. At $n = 5{,}000$ and $n = 2{,}000$ the model memorizes noticeably. The ratio also rises with the number of training epochs: the source extends training to 40,000 epochs, ten times its own default, and at $n = 1{,}000$ the model reaches over $90\%$ under that extension.

```quote
We train an EDM model on the CIFAR-10 dataset without applying data augmentation (to avoid any ambiguity regarding memorization) and evaluate the ratio of memorization among 10k generated images. Remarkably, we observe a memorization ratio of zero throughout the entire training process, as illustrated by the bottom curve in Figure 1. [...] As shown in Figure 1, when $|\mathcal{D}|=\,$20k or 10k, the memorization ratio remains close to zero. However, upon further reducing the training dataset size to $|\mathcal{D}|=\,$5k or 2k, the EDM models exhibit noticeable memorization. [...] In Figure 1, when $|\mathcal{D}|=\,$1k, the model achieves over 90% memorization.
```

## Method

The model is the DDPM++ U-Net of the source, with 2 residual blocks per resolution and a channel multiplier of 128, giving 256 channels at each of the $32 \times 32$, $16 \times 16$ and $8 \times 8$ resolutions. Data augmentation is disabled, as in all the source's experiments (Appendix B). It is trained with Adam at a learning rate of $2 \times 10^{-4}$ and a batch size of 512, with the learning rate and the exponential moving average rate warmed up over the first 200 epochs; afterwards the learning rate is held at $2 \times 10^{-4}$ and the EMA rate at $0.99929$. The number of epochs is held fixed across dataset sizes, so smaller sets see fewer total steps. The memorization ratio is computed on 10,000 generated images with the nearest-neighbour criterion of [[Memorization ratio]], and the highest ratio during training is reported.

## Remarks

- The sizes are the ones in the statement. The source reports no asymptotic regime, and the dataset size is not a condition in the wiki's sense; the finding is a comparison of the sizes that were tried.
- The memorization ratio is a nearest-neighbour measure with an empirical threshold, not a likelihood.
- The source reports that the ratio also depends on the data dimension, the model width, the time embedding and the skip connections (Sections 3 and 4); the statement fixes the model and varies only the training-set size.
- The source does not report the initialization of the network.
