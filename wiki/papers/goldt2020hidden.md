---
type: paper
title: "Modelling the influence of data structure on learning in neural networks: the hidden manifold model"
authors: [Sebastian Goldt, Marc Mézard, Florent Krzakala, Lenka Zdeborová]
year: 2020
venue: "Physical Review X 10(4), 041044"
arxiv: "1909.11500"
doi: 10.1103/PhysRevX.10.041044
summary: Introduces the hidden manifold model, structured data whose inputs lie on a lower-dimensional manifold and whose labels depend only on the latent coordinates, and solves online learning of a two-layer network on it.
review: draft
---

## What it shows

- Generates data sets of `P` inputs in `N` dimensions — this wiki writes the input dimension $d$ and the number of examples $n$ — from $D$ feature vectors collected in a feature matrix $F \in \mathbb{R}^{D \times d}$ and $n$ i.i.d. standard Gaussian latent vectors $q^\mu$, so that the inputs $x^\mu = \varphi(F q^\mu/\sqrt{D})$ lie on a $D$-dimensional manifold folded into $\mathbb{R}^d$ by a folding function $\varphi$ (Section II, Eq. (4)).
- Labels come from a two-layer teacher network acting on the latent coordinates $q^\mu$, not on the inputs $x^\mu$ (Section II, Eq. (5)); the paper calls these two ingredients — low-dimensional manifold inputs and labels that depend on the manifold position — the key ones (Section VI).
- Proves a Gaussian Equivalence Property (Property III.1) for the local fields: in the limit in which `N` and `D` grow together with `K`, `M` and the latent ratio $\delta =$ `D/N` finite and under the balance condition (14) on the weights and the feature matrix, the local fields of a student and of a teacher are jointly Gaussian, with covariances assembled from order parameters and the three coefficients $a = \langle \varphi(u)\rangle$, $b = \langle u\, \varphi(u)\rangle$, $c = \langle \varphi(u)^2\rangle$ of the folding function at a standard normal $u$; the derivation computes the moments up to fourth order and leaves the higher moments to a future proof (Section III.1, Appendix A.2), and the results built on the property take `P` to grow as well with the sample ratio $\alpha =$ `P/N` fixed (Section I.1).
- As a consequence the data matrix is replaced, as far as the local fields are concerned, by a noisy linear model $\tilde{X} \simeq a\mathbf{1} + b\, C F + (c - a^2 - b^2)Z$ with an i.i.d. standard Gaussian noise matrix $Z$, where $C$ collects the latents $q^\mu$ as rows (Section III.1, Eq. (23)); the property holds for deterministic or learnt feature matrices, such as Hadamard or Fourier matrices, as long as the balance condition and the normalisation of Eqs. (13) and (14) hold.
- Uses the property to derive closed integro-differential equations for the order parameters of a two-layer student with a number of hidden units $K_1$ of order one trained by online (one-pass) SGD, and the generalisation error as a function of them at all times (Section III.2, Eqs. (26), (29), (35), (38), (39)).
- Finds the specialisation of student units on the manifold: all student units overlap every teacher unit alike at first, then each aligns with one teacher unit as the error falls (Section IV.1, Figure 3); the same two-phase pattern appears when the same networks are trained on MNIST and CIFAR10 (Section V.1, Figures 8 and 10).
- Reports that hard and easy examples — training images consistently classified correctly or incorrectly after a single epoch — exist in the hidden manifold model and in a teacher acting on structured inputs, but not in the canonical teacher-student setup with Gaussian inputs, so unrealisability alone does not produce them (Section V.2, Figure 9).
- Analyses the limit of a small latent ratio $\delta$, which the paper takes from earlier estimates — around $14/784$ for MNIST and $35/3072$ for CIFAR10, its refs [12-15] — where, under the approximation that the order-parameter densities are constant in the eigenvalue and for i.i.d. feature matrices, the integro-differential equations reduce to ODEs (Section IV.3).

> [!notation]
> - $D$ — the latent dimension: the dimension of the manifold the inputs lie on.
> - $F$ — the feature matrix of the generator, in $\mathbb{R}^{D \times d}$.
> - $C$ — the matrix whose rows are the latent vectors $q^\mu$, in $\mathbb{R}^{n \times D}$; the source writes it `C`.
> - $q^\mu$ — the latent vector of example $\mu$; the source writes it `c_μ`.
> - $a$ — the first coefficient $\langle \varphi(u)\rangle$ of the folding function.
> - $c$ — the third coefficient $\langle \varphi(u)^2\rangle$ of the folding function; the latent vectors are written `c_μ` in the source, a different symbol from this one.
> - $u$ — a standard normal variable, the argument at which the coefficients of the folding function are evaluated.
> - $Z$ — the i.i.d. standard Gaussian noise matrix of the equivalent linear model, in $\mathbb{R}^{n \times d}$.
> - $\alpha$ — the ratio of samples to input dimension, `P/N` in the source's symbols.
> - $\delta$ — the ratio of latent to input dimension, `D/N` in the source's symbols.
> - $K_1$ — the number of hidden units of the student, written `K` in the source. Here $K_1$ counts units, not a kernel.
> - $\mu$ — the index of a training example, as in [[Teacher-student regression on Gaussian inputs]].

## Limits

- The analysis is for online (one-pass) SGD only; samples seen many times create correlations the theory does not cover, which the authors leave to future work (Section VI).
- The student is a two-layer network; the extension to multi-layer networks is stated as an open problem, as is the multi-layer generative model, and conditioning the latents on the labels, $p(c \mid y)$, is another proposed direction (Section VI).
- The fixed-point argument for the asymptotic error is not a proof: the authors say that a rigorous derivation would require a proof of global convergence of the equations of motion, which remains open, and that the predictions need comparison with simulations (Section III.2).