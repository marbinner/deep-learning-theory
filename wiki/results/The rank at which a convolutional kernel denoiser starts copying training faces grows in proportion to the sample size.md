---
type: result
summary: With the kernel of an infinitely wide convolutional network on CelebA, the number of leading eigenvectors that gives plausible faces hardly depends on the sample size, and the number that gives copies grows in proportion to it.
rigor: empirical
provenance: published
source: "[[urfin2026first]]"
locator: "Section 3.1, Figures 3 and 4; Appendices E.1 and E.2"
assumes: ["[[CelebA]]", "[[Finitely many frozen noise copies of each training example]]", "[[Infinitely many channels]]"]
uses: ["[[Convolutional neural tangent kernel]]"]
unreported: []
architectures: ["[[Convolutional networks]]", "[[Diffusion models]]"]
shows: ["[[Memorization of the training set]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Fit the denoiser of a flow-matching model by regression with the [[convolutional neural tangent kernel]] on grayscale [[CelebA]] faces of $32 \times 32$ pixels, with eight [[Finitely many frozen noise copies of each training example|frozen noise copies]] of each of $n$ images and $n$ between 256 and 3072. Keep only the leading eigenvectors of the kernel matrix. In the lazy regime this stands for stopping the training early.

The quality of the generated faces, measured by the Fréchet inception distance, improves at nearly the same number of eigenvectors for every $n$. With more images the best distance is lower, up to about $n = 2048$. The fraction of generated samples that copy a training image starts to rise at a number of eigenvectors that is proportional to $n$. The test loss is smallest when about $n$ eigenvectors are kept, for $n$ large enough. For small $n$ copying starts before the faces are plausible.

```quote
The threshold marking the onset of generalization is therefore essentially independent of $n$, whereas the memorization threshold scales linearly with $n$, as shown by the inset, where rescaling $r$ by $n$ makes all curves collapse. The train and test losses (middle panel) exhibit the same pattern: the training error decreases monotonically with $r$, while the test error develops a clean minimum around $r\approx n$ for $n$ sufficiently large
```

## Method

The kernel is computed in closed form for a deep convolutional network with filters of $3 \times 3$ pixels and rectified linear units, separately at each level of noise. The input is a straight-line mixture of image and noise, which the source shows to be equivalent to the usual noising after a change of time and scale (Appendix B). A generated sample counts as a copy when its cosine distance to the nearest training image is below one third of that to the second nearest. For this count the generation starts from the noises used in training. The Fréchet inception distance compares 2,048 samples generated from fresh noise with 2,048 held-out images.

## Remarks

- **What is learned.** The kernel is fixed, so no features are learned. The training set and its noises are fixed. The number of eigenvectors is a stand-in for the training time and no training is run.
- Starting from the training noises makes copying easier than starting from fresh noise, as [[Memorization ratio]] is usually measured.
- The kernel matrix has two groups of eigenvalues, as in [[A lazily trained denoiser learns the covariance of the data before the noise of its training copies by a factor n over d]]. The first group has about $n$ of them on faces, where the theorem for independent sub-Gaussian entries gives $d$. The source says that this likely reflects the strong anisotropy and the low intrinsic dimension of natural images.
