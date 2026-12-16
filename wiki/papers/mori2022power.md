---
type: paper
title: "Power-law escape rate of SGD"
authors: [Takashi Mori, Liu Ziyin, Kangqiao Liu, Masahito Ueda]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning (ICML 2022), PMLR 162:15959-15975"
arxiv: "2105.09557"
summary: Derives a power-law escape rate for SGD on the mean-square loss by changing time to the logarithmic loss landscape, with an exponent set by the loss ratio to the saddle, the Hessian eigenvalues and the effective dimension.
review: draft
---

## What it shows

- Under a decoupling approximation for the mean-square loss, derives the SGD noise covariance near a local minimum as proportional to the loss value and the Hessian (Section 3.1, Eq. (6)).
- Uses a random time change to write the multiplicative-noise Langevin equation as an additive-noise equation on the logarithm of the loss with diffusion matrix proportional to the Hessian at the minimum and to the learning rate over the batch size (Section 3.2, Eq. (14)).
- States the escape rate from a local minimum under a quasi-stationary approximation, a most probable escape path through a saddle, Hessian outliers and a low-dimensional subspace assumption, as a power law in the loss ratio to the saddle with an exponent set by the batch size, the learning rate, the Hessian eigenvalue along the path and the effective dimension (Theorem 4.7).
- Notes that a minimum whose effective dimension exceeds twice the batch-size-to-learning-rate ratio times the inverse path curvature plus one is unstable, and tests the power-law formula in linear regression and on a one-hidden-layer ReLU network on MNIST (Sections 5.3.1 and 5.3.2, Figure 3).

## Limits

- The result rests on several approximations: the decoupling approximation, the continuous-time SDE limit, the neglect of the gradient-mean square term, and the Kramers-type assumptions of quasi-stationarity and a dominant most probable escape path; the source states the decoupling approximation and related covariance approximations in Section 3.1 and discusses them in Appendix A, states the continuous-time approximation in Section 2.2, and states the Kramers-type assumptions in Section 4 (Assumptions 4.3 and 4.4, used in the proof in Appendix B).
- The covariance proportional to loss and Hessian is derived for the mean-square loss; the paper argues it extends to other losses and checks proportionality on networks, but the theorem is stated for the mean-square loss.
- The escape-rate formula is asymptotic in a vanishing ratio of learning rate to batch size and assumes the Hessian at the minimum has a finite number of outlier eigenvalues spanning the dynamics; the experimental checks estimate the effective dimension rather than measure it exactly.
