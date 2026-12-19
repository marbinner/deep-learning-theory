---
type: result
summary: Conditioning a diffusion model on a unique class label for each training image raises its memorization ratio on the full 50,000-image CIFAR-10 set from zero to more than 65%.
rigor: empirical
provenance: published
source: "[[gu2025memorization]]"
locator: "Section 6, 'Unique class condition', and Figure 5(c)"
assumes: ["[[CIFAR-10]]", "[[Denoising score matching]]", "[[Adam]]", "[[Unique class labels]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Memorization of the training set]]"]
quantity: ["[[Memorization ratio]]"]
about: ["[[Why diffusion models generalize]]"]
review: draft
---

Train two EDM diffusion models on the full 50,000 images of [[CIFAR-10]], without data augmentation, with the DDPM++ U-Net denoiser of the source's basic setup (a U-Net with two residual blocks per resolution), by [[Denoising score matching]] with [[Adam]]. The first is unconditional. The second is conditioned on [[Unique class labels]]: each training image gets its own class, so the label identifies the image rather than describing its content. The unconditional model has a [[Memorization ratio|memorization ratio]] of zero throughout training, even when training is extended to 12,000 epochs. The conditional model reaches more than $65\%$ within 12,000 epochs. The source says the labels make each training sample easier to retrieve when its own label is supplied at generation time.

```quote
We consider an extreme scenario where each training sample in $\mathcal{D}$ is assigned a unique class label, which can be regarded as the case of $C=|\mathcal{D}|$. [...] Inspired by this, we extend this condition mechanism to encompass the entire CIFAR-10 dataset, which contains $|\mathcal{D}|=\,$50k samples. [...] As illustrated in Figure 5(c), the unconditional EDM maintains a memorization ratio of zero throughout the training process even extending it to 12k training epochs. However, upon conditioning on the unique labels, we observe a notable shift on memorization. The trained conditional EDM achieves more than 65% memorization ratio within 12k training epochs, a significant increase compared to its previous performance.
```

## Method

The two models use the same EDM training configuration as the source's CIFAR-10 experiments, which disable data augmentation: the DDPM++ U-Net, Adam with a learning rate of $2 \times 10^{-4}$ and a batch size of 512, and the same learning-rate and exponential-moving-average schedules. The conditional model adds a class embedding for the label. Both are trained on the same 50,000 images. The source states no duration of its own for either run: it reports the unconditional model's memorization ratio as zero throughout training even when its training is extended to 12,000 epochs, and the conditional model's ratio as more than $65\%$ within 12,000 epochs. The memorization ratio is computed on 10,000 generated images with the nearest-neighbour criterion of [[Memorization ratio]].
## Remarks

- The label does not describe the image content; it identifies the image. The source says the training samples become strongly associated with their input conditions, which makes them easier to retrieve when the same condition is applied (Section 6).
- The source also reports that random labels raise memorization, and that the number of classes matters (Section 6). Unique labels are a condition of their own in the source, kept apart from random labels (Appendix D).
- The result is on the full CIFAR-10 training set, where the unconditional model does not memorize. The two models are trained on the same 50,000 images with the same DDPM++ U-Net; the source changes the input condition, adding a class embedding to the model and adjusting the training objective (Section 6).
- The source does not report the initialization of the network.
- On [[Why diffusion models generalize]]: on the full CIFAR-10 training set with the DDPM++ U-Net, the unconditional model's [[Memorization ratio|memorization ratio]] is zero while the model conditioned on [[Unique class labels]] reaches more than $65\%$ within 12,000 epochs, so changing the conditioning moves a trained diffusion model at this size from generating new samples to replicating a large proportion of its training set, more than $65\%$ of 10,000 generated images by the nearest-neighbour criterion; the open problem asks which part of the training decides whether a model reproduces its training set or generates new samples, and this is the reader's connection: at a size where the unconditional model does not memorize, the conditioning is what the source changes between the two models.
