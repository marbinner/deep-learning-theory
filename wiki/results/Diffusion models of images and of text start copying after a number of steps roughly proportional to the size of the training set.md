---
type: result
summary: In image and language diffusion models far larger than their training sets, training and validation loss fall together until a time that grows roughly in proportion to n. Copies of the training data appear after it.
rigor: empirical
provenance: published
source: "[[favero2025bigger]]"
locator: "Section 3, Figures 1 and 3; Appendices C, D and E, Figure 9"
assumes: ["[[CIFAR-10]]", "[[U-Net]]", "[[Denoising score matching]]", "[[Variational loss of a discrete diffusion model]]", "[[Adam]]", "[[The dataset is far smaller than the model]]"]
uses: ["[[Memorization ratio]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]", "[[Transformers]]"]
shows: ["[[Memorization of the training set]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]", "[[Early stopping]]"]
review: draft
---

Two diffusion models are trained on small training sets of different size $n$, for the same number of steps.

- **Images.** A [[U-Net]] with half a billion parameters, on 2,048 to 16,384 images of [[CIFAR-10]].
- **Text.** A transformer with 165 million parameters, trained to fill in masked characters, on 64 to 1,024 sequences of 256 characters from Wikipedia text.

In both, the training and the validation loss first fall together. At some time they separate, and from then on more and more generated samples are copies of training examples. The time of separation grows roughly in proportion to $n$: a power law fits it with the exponent $1.11 \pm 0.04$ for images and $0.96 \pm 0.04$ for text.

Stopped at the time of separation, the image model trained on 16,384 images generates no copies, and its samples have the best quality of the whole run.

```quote
Initially, both train and validation loss decrease, indicating that the model is generalizing, i.e., approaching the population score. However, at some critical time $\tau_{\rm mem}$, the two losses bifurcate, signaling the onset of memorization. After this point, the number of copies among generated images steadily increases. [...] The onset of memorization $\tau_{\rm mem}$ scales approximately linearly with the training set size $P$, as indicated in the insets of Figure 1.
```

## Method

The image model is trained with [[Adam]] at a learning rate of $10^{-4}$, a batch of 128 and dropout, for 262,144 steps. A generated image is a copy if its distance to the nearest training image is less than a third of that to the second nearest, as for the [[memorization ratio]], counted on 32,768 samples. The copying of text is measured by the share of characters that a generated sequence has in common with the nearest training sequence. The time of separation is the first step at which the gap between validation and training loss exceeds a fixed value. The exponents are fitted at one such value, and the times at two others are close by. The curves and the times are averages over three runs (Appendices B, D and E).

## Remarks

- **What is learned.** Both networks are trained in full, so their features change. The training set is fixed and used again and again. The times are numbers of training steps, up to 262,144 for images.
- At the end of the run the share of copies is 1% for the largest image set and 100% for the smaller ones (Section 3.1).
- The law was used to predict. A fit on at most 2,048 images gives the time for 16,384 images with an error of 12% (Appendix D).
- For the text-to-image model Stable Diffusion, fine-tuned on small sets of captioned images, the time at which the losses separate is also proportional to $n$ (Appendix C, Figure 7). On strings of a [[random hierarchy model]] the copying time grows in the same way (Section 5, Figure 4).
- The quality is the Fréchet inception distance to the whole of CIFAR-10. It is 5.4 at the best time, and it gets worse later, as copies reduce the variety of the samples.
- The source names Adam for the image model. For the text model it refers to the settings of an earlier paper.
- [[A U-Net denoiser starts copying its training faces after a number of steps proportional to the size of the training set]] is a concurrent and independent measurement on faces.
