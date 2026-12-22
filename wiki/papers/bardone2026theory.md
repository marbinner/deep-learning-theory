---
type: paper
title: "A theory of learning data statistics in diffusion models, from easy to hard"
authors: [Lorenzo Bardone, Claudia Merger, Sebastian Goldt]
year: 2026
venue: "ICML"
arxiv: "2603.12901"
summary: "Proves that online SGD on a single-neuron denoiser finds a direction visible in the covariance long before a direction visible only in higher cumulants, and measures the same order in U-Net denoisers on images."
review: draft
---

## What it shows

- A U-Net trained by denoising score matching on grayscale CIFAR-10 has, for about its first $10^{3}$ steps, the same test loss on real images as on samples of a Gaussian with the same mean and covariance. Only later is its loss lower on the real images. The same order appears on $10^{5}$ CelebA images (Section 2, Figure 1, Appendix A.2).
- For a denoiser with one neuron and a skip connection, trained by online SGD on the sphere, the number of samples needed to find a planted direction is set by one integer, the diffusion information exponent. It is computed from the Hermite coefficients of the data and of the activation (Section 4.1, Propositions 4.3 and 4.4).
- When the data have one direction of larger variance and one non-Gaussian direction of unit variance, the first can be found from a number of samples that is linear in the dimension up to logarithms. If the two latent variables are independent, the second is found much later at the same learning rate, and at small learning rates not before $d^3$ samples. If they are positively correlated, both can be found at the nearly linear size (Proposition 4.6).
- Without the constraint to the sphere, SGD on the same denoiser contracts to the zero weight for many activations, including the one that matches the exact score of the data. In the experiments a wider network finds the spike with several activations for which one neuron fails. Depth helps some activations and harms others (Proposition 4.7, Sections 4.4 and 4.5).

## Limits

- Every theorem is about one neuron and one or two planted directions. The neuron does learn a direction in input space, so this is feature learning, but of the smallest kind.
- The theorems take a new independent example at every step. There is no fixed training set, and the paper does not discuss memorization.
- The loss is at one fixed noise level, and generation is not analysed (Section 3.1).
- The cubic number is a property of online SGD. The paper expects that other algorithms need fewer samples, of the order of the square of the dimension (Section 4.1).
- The image experiments use Adam on a U-Net. The paper says that an exact match of the time scales with the theory is not expected (Section 4.2).
