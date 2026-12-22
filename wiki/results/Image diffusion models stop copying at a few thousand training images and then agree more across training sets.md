---
type: result
summary: U-Nets and diffusion transformers trained on two disjoint image sets mostly reproduce them at up to 1,000 images, and from 3,000 images on generate images that are no closer to their own set and that agree more as the sets grow.
rigor: empirical
provenance: published
source: "[[wang2026random]]"
locator: "Section 6, Figure 5; Appendix D.3"
assumes: ["[[FFHQ]]", "[[LSUN]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[U-Net]]", "[[Denoising score matching]]", "[[Adam]]"]
uses: ["[[Optimal linear denoiser of a training set]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Generalization of a generative model]]", "[[Memorization of the training set]]"]
supports: ["[[Denoisers trained on disjoint subsets learn the same model at a large sample size]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Train a [[U-Net]] and, on some of the datasets, a diffusion transformer on each of two disjoint sets of $n$ images, for $n$ from 300 to 30,000 and always 50,000 steps. Generate images from both models with the same initial noise.

- At $n \le 1000$ the models mostly reproduce training images.
- At $n \ge 3000$ a generated image is about as far from the nearest image of its own training set as from the nearest image of the other set. The images of the two models are more alike for larger $n$. This gain is mostly in the directions of largest variance. In the other directions the difference stays the same or grows.
- At the smaller of these sizes the generated images have too little variance in the directions in which the data vary by a middle or a small amount. This is gone at about 30,000 images.
- At $n = 30{,}000$, for a U-Net on [[FFHQ]] faces, the noises for which the theory of the [[optimal linear denoiser of a training set|linear denoiser]] predicts a larger difference between the two models do show a larger one, with a rank correlation (Spearman) of 0.33 over 1,000 noises.

```quote
Memorization phase ($n\leq 1000$): models largely reproduce training samples (Fig. 5A,B), and samples are much closer to the nearest neighbor in their training split than the control split, consistent with prior observations. [...] Renormalization phase ($n\geq 3000$): the samples have comparable distance to the neighbor in the training split and control split, showing generalization.
```

## Method

The images are faces of FFHQ at 32 and 64 pixels, animal faces of AFHQ at 32 pixels, churches and bedrooms of LSUN at 32 and 64 pixels, CIFAR-10 and CIFAR-100. The U-Net is trained on all of them and the transformer on some. The training uses the noise levels and scaling of EDM, [[Adam]] at a learning rate of $10^{-4}$ and batches of 256. Images are generated with the deterministic Heun solver. Distances are mean squared differences of pixels.

## Remarks

- **What is learned.** The networks are trained in full on fixed training sets, for one fixed number of steps. The source does not measure whether their features move. The effect of the training time is a separate experiment, [[A U-Net denoiser approaches the linear denoiser of its training faces and later drifts away]].
- The size at which copying stops depends on the capacity of the network and on the resolution (Section 6), so the two numbers are those of these models.
- The linear theory does not cover the first phase, since a linear denoiser cannot memorize single images. In the second phase it predicts where the models differ and not by how much: the differences between networks are much larger.
- With training sets chosen to differ in their mean or variance, the models agree much less (Section 3). This speaks for shared second-order statistics as one cause of the agreement.
