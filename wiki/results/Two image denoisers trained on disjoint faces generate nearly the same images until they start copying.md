---
type: result
summary: Two U-Nets trained on disjoint sets of 2,048 CelebA faces turn the same noise into nearly the same images early in training. Once they start to copy, their images drift apart, each towards its own training set.
rigor: empirical
provenance: published
source: "[[favero2025bigger]]"
locator: "Section 3.1, Figure 2; Appendix B.1"
assumes: ["[[CelebA]]", "[[U-Net]]", "[[Denoising score matching]]", "[[Adam]]", "[[The dataset is far smaller than the model]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Generalization of a generative model]]", "[[Memorization of the training set]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]", "[[Early stopping]]"]
review: draft
---

Train two [[U-Net]] denoisers of the same kind on two disjoint sets of $n = 2{,}048$ [[CelebA]] faces. At several times during training, let both generate images from the same noise.

- Until the time at which copying starts, about 4,000 steps, the two networks generate nearly the same images.
- After it, the similarity between the images of the two networks falls, from about 0.9 to about 0.5 at the end of the run. The similarity between the images of each network and its own training set goes on rising.

```quote
Before memorization ($\tau<\tau_{\rm mem}$), the two models generate nearly identical images, indicating that they are dynamically learning the same underlying distribution. [...] During memorization ($\tau>\tau_{\rm mem}$), the similarity between the models’ generated images decreases monotonically, while the similarity between each model’s generated images and its own training set increases.
```

## Method

The networks are trained with [[Adam]] at a learning rate of $10^{-4}$ and a batch of 128, for up to 262,144 steps. Both the starting noise and the noise of the reverse process are the same for the two networks. The similarity is the cosine of the angle between two images after whitening. The numbers and the time at which copying starts are read from Figure 2, where the source marks that time.

## Remarks

- **What is learned.** The networks are trained in full, so their features change. Each training set is fixed and used again and again. The time is the number of training steps.
- [[Denoisers trained on disjoint subsets learn the same model at a large sample size]] finds such agreement at the end of training, at 100,000 images. Here the training set is about fifty times smaller, and the agreement is there for a while and is lost.
- Agreement is not quality. The images on which the two networks agree early can lack a coherent face, and the source calls this stage partial generalization (Sections 3.1 and 5).
- One training set size is reported, so this experiment does not test how the time grows with $n$.
