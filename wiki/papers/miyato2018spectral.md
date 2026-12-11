---
type: paper
title: "Spectral Normalization for Generative Adversarial Networks"
authors:
  - Takeru Miyato
  - Toshiki Kataoka
  - Masanori Koyama
  - Yuichi Yoshida
year: 2018
venue: "International Conference on Learning Representations (ICLR 2018)"
arxiv: "1802.05957"
summary: Introduces spectral normalization, which divides each weight matrix by its largest singular value, and reports that spectrally normalized GANs generate images of better or equal quality than most methods on CIFAR-10, STL-10 and ImageNet.
review: draft
---

## What it shows

- It defines spectral normalization: each weight matrix $W$ of a layer is replaced by $W/\sigma(W)$, so that the layer's Lipschitz constant, the largest singular value of $W$, equals $1$; when every activation is 1-Lipschitz, the Lipschitz constant of the whole function is then bounded by the product of the layers' spectral norms, and by $1$ when every layer is normalized (Section 2.1, Eqs. (6) to (8)).
- It estimates $\sigma(W)$ by the power iteration, keeping a random unit vector per weight and reusing the one from the previous update, so that one round of the iteration per update suffices in their experiments (Section 2.2 and Appendix A, Algorithm 1).
- Its gradient analysis reads the second term of the derivative of the normalized weights as a data-dependent regularization of the first singular component, with an adaptive coefficient that prevents the column space of $W$ from concentrating into one direction (Section 2.3, Eqs. (11) and (12)).
- It contrasts spectral normalization with weight normalization, which requires the sum of the squared singular values to equal $d_o$ — up to a scaler, the same as Frobenius normalization — and which at the maximizing configuration puts the matrix at rank one, and with orthonormal regularization, which sets every singular value to one and destroys the information about the spectrum; spectral normalization scales only the maximum singular value to one and leaves the rest of the spectrum free (Section 3).
- In GAN experiments with convolutional discriminators and generators on CIFAR-10 and STL-10, the best scores of spectral normalization are better than almost all other compared methods on both datasets — better than weight clipping, batch normalization, layer normalization and weight normalization on both, and better than the gradient penalty (GAN-GP and WGAN-GP) on CIFAR-10, which has no STL-10 result — while on STL-10 they fall behind orthonormal regularization in inception score (8.28 against 8.56), which also scores higher on CIFAR-10 (7.40 against 7.42), and its FID is better than that of spectral normalization on both datasets (29.0 against 29.3 on CIFAR-10, 46.7 against 53.1 on STL-10); the paper notes that orthonormal regularization performed slightly better than spectral normalization with its optimal setting, and that SN-GANs fell behind orthonormal regularization for STL-10 at the same number of iterations (Section 4.1, Tables 1 and 2); they are more robust to aggressive learning rates, where WGAN-GP fails to train good GANs at high learning rates and high momentum on both datasets (Section 4.1); the singular values of their discriminator weights are more broadly distributed, where those of weight-clipped and weight-normalized layers concentrate on a few components (Figure 3).
- On conditional ImageNet generation at $128 \times 128$, GANs without normalization and with layer normalization collapse early in training, while spectral normalization and orthonormal regularization produce images, and the inception score of spectral normalization keeps improving after that of orthonormal regularization plateaus (Section 4.2, Figure 5).
- In an appendix it splits a layer into the spectrally normalized weight matrix and a learned scalar, a reparametrization that compromises the 1-Lipschitz constraint at that layer and improves the inception score of WGAN-GP on a regular CNN (Appendix E).

## Limits

The paper states no theorem: the bound on the Lipschitz constant of the normalized network is an inequality the source writes down from the definition of the spectral norm (Eq. (7)), and the comparisons between methods are experiments on the settings of Tables 1 and 2, over six hyperparameter settings and two datasets. The claim that spectral normalization prevents the column space of $W$ from concentrating is an interpretation of the gradient formula (Eq. (12)), not a result. The reparametrization of Appendix E is reported for WGAN-GP with the CNN of the main experiments; the source itself notes that the reparametrization compromises the Lipschitz constraint and needs other means, such as the gradient penalty, to control it.