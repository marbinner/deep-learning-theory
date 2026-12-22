---
type: result
summary: For about its first thousand Adam steps, a U-Net trained to denoise grayscale CIFAR-10 has the same test loss on real images as on Gaussian samples with their mean and covariance, and only later a lower one.
rigor: empirical
provenance: published
source: "[[bardone2026theory]]"
locator: "Section 1.1, Section 2, Figure 1 and Appendix A"
assumes: ["[[CIFAR-10]]", "[[CelebA]]", "[[U-Net]]", "[[Denoising score matching]]", "[[Adam]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Simplicity-to-complexity learning order]]"]
about: ["[[Why diffusion models generalize]]"]
review: draft
---

Train a [[U-Net]] by [[denoising score matching]] with [[Adam]] on grayscale [[CIFAR-10]] images. During training, measure its loss on held-out images and on two sets of Gaussian samples: one with the mean of the images and identity covariance, and one with their mean and covariance. At first the loss is the same on all three. The network then does better on the samples that also match the covariance than on those that match only the mean. For about the first $10^{3}$ steps its loss on the real images equals its loss on the Gaussian samples with the same mean and covariance. After that it is lower on the real images. The same order is seen on $10^{5}$ [[CelebA]] images.

```quote
Specifically, we find for the first $\approx 10^{3}$ steps of training, a U-Net trained to denoise CIFAR10 images achieves the same test loss on the CIFAR10 test set as it does on samples from a Gaussian distribution that have the same mean and covariance as the CIFAR10 images. In other words, the denoiser only relies on pair-wise correlations between pixels to denoise images up to that point in training.
```

## Method

The images are converted to grayscale, and those of CelebA are reduced to $80 \times 80$ pixels. The network has a sinusoidal embedding of the diffusion time and is trained on $10^{3}$ noise levels with batches of 100 images, at a learning rate of $10^{-3}$ on CIFAR-10 and $10^{-4}$ on CelebA. The curves are averages over three initializations on CIFAR-10 and two on CelebA, on $5 \cdot 10^{3}$ test samples. The loss is reported averaged over the noise levels and also at one fixed level (Figures 1 and 6 of the source).

## Remarks

- **What is learned.** The network is trained in full, so its features can move; the source does not measure whether they do. The training set is fixed, and the times reported are early: the experiment does not reach memorization and does not ask about it.
- An equal loss on two distributions says that the network does not yet use what tells them apart. It does not say that the network is a linear map at that time.
- The curves on CelebA are noisier, which the source puts down to the learning rate.
- The order is the one proved for one neuron in [[A single-neuron denoiser learns a covariance spike long before an independent cumulant spike]]. The source does not claim that the times agree: the experiment uses Adam and a deep network.
