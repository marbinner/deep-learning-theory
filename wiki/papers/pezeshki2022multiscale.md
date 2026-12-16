---
type: paper
title: "Multi-scale Feature Learning Dynamics: Insights for Double Descent"
authors: [Mohammad Pezeshki, Amartya Mitra, Yoshua Bengio, Guillaume Lajoie]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning, PMLR 162:17669-17690"
arxiv: "2112.03215"
summary: "Solves the training-time dynamics of a linear teacher-student model with anisotropic input covariance and attributes epoch-wise double descent to features learned on different timescales."
review: draft
---

## What it shows

- Studies a linear teacher-student setup in which Gaussian latent inputs $z$ are passed through a fixed modulation matrix $x = F^\top z$ before a linear student is trained by SGD on the regularized squared loss, in the high-dimensional limit with $n/d$ fixed (Section 2.1).
- Gives exact expressions for the teacher-student alignment $R(t)$ and student norm $Q(t)$ for a general modulation matrix in terms of the singular values of the student input covariance (Eqs. 9–10), and, under Assumption 1, approximate closed-form replica expressions for $R(t)$, $Q(t)$ and the generalization error when $F$ has two singular values $\sigma_1$ and $\sigma_2$ with condition number $\kappa = \sigma_1/\sigma_2$ (Section 2.2, Eqs. 11–15).
- Explains epoch-wise double descent as a multi-scale effect: the paper states that the learning speed of each feature is scaled by its singular value (while Eq. (11) puts its square in the time scale), so fast-learning features produce an initial U-shaped curve and overfitting while slower-learning features later produce a second descent (Section 2.2 and Figure 3).
- Shows that regularization strength $\lambda$ and inverse training time $1/(\eta t)$ enter the effective objective together, so intermediate regularization behaves like early stopping and can remove the second descent (Section 3.1 and Appendix B).
- Validates the analysis with simulations of the teacher-student model and a qualitative comparison with a ResNet-18 on CIFAR-10 with 15% label noise (Figures 2 and 4).

> [!notation]
> - $z$ — the latent input vector.
> - $F$ — the fixed modulation matrix.
> - $Q$ — the squared modulated norm of the student; the source writes it `Q`.
> - $\kappa$ — the condition number $\sigma_1/\sigma_2$ of the modulation matrix.

## Limits

- The closed-form analytical expressions of Section 2.2 are obtained by the replica method as approximate solutions; the exact dynamics for a general modulation matrix still requires the empirical eigenvalues of the input covariance.
- The student is linear and the anisotropy is fixed by the modulation matrix rather than learned by a network; the analysis has no width parameter.
- The phenomenon explained is epoch-wise double descent in training time, not model-wise double descent as a function of width or the prediction of its peak width.
