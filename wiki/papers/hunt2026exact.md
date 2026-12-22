---
type: paper
title: "An exact information theory of generalization phase transitions in Bayesian diffusion models"
authors: [Henry Hunt, Mason Kamb, Surya Ganguli]
year: 2026
venue: "arXiv preprint"
arxiv: "2607.08041"
summary: "Studies denoisers in which each pixel sees only part of the noisy image, finds at which sample size and noise they stop memorizing, and compares them with U-Nets and diffusion transformers early in training."
review: draft
---

## What it shows

- An information-restricted Bayesian denoiser estimates each pixel by the posterior mean over the training set, given only a restricted observation of the noisy image, such as a patch around the pixel. It is computed from the training set, and nothing is trained (Section 2.1, Eq. 3).
- Such a denoiser collapses onto one training example when the logarithm of the sample size is below the mutual information between the clean image and the observation. Above it, many training examples share the weight (Section 4, Eqs. 4 and 5, Theorems D.1 and D.2).
- Above the boundary, the denoisers of two independent training sets converge to the same function (Proposition 4.1, Theorem D.4).
- For patches, the critical size grows with the noise level, so a denoiser that follows the boundary starts with large patches and ends with small ones (Section 5.1, Theorem 5.2). For images with a power spectrum close to scale invariance, the logarithm of the sample size that is needed grows as a small power of the image side, not as the number of pixels (Section 5.2, Eq. 8).
- U-Nets made of convolutions only were trained for 300 epochs on CelebA and CIFAR-10 at 32 pixels. The patch size at which the patch denoiser fits them best lies just below the critical size at which it would memorize (Section 5.1, Figure 5, Appendix E.5).
- U-Nets with attention and diffusion transformers, trained on 10,000 images, generate nearly the images that the patch denoiser of the same training set generates. The agreement is highest after about 10 to 30 epochs and then declines slowly (Section 3, Tables 1 and 2).

## Limits

- The phase boundary is about the closed-form denoiser. There is no training time in it, and the time on its axis is that of the diffusion.
- Generalization means here that the denoiser no longer depends on the training set. The restriction can bias it, so it need not be the denoiser of the true data distribution (Section 2.1).
- The paper says that the theory cannot capture biases that come from the architecture or from the learning dynamics (Section 6).
- The boundary is derived with the random energy model and a saddle point approximation. Its corrections vanish as the logarithm of the sample size grows (Appendix D.5).
- The comparison with trained networks is on small images and on training sets of 10,000 examples, and the patch sizes are calibrated on held-out images (Appendix H).
