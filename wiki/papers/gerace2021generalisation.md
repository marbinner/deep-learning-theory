---
type: paper
title: "Generalisation error in learning with random features and the hidden manifold model"
authors: [Federica Gerace, Bruno Loureiro, Florent Krzakala, Marc Mézard, Lenka Zdeborová]
year: 2021
venue: "Journal of Statistical Mechanics: Theory and Experiment 2021(12), 124013; ICML 2020"
arxiv: "2002.09339"
doi: 10.1088/1742-5468/ac3ae6
summary: Computes by the replica method the generalisation error of ridge-regularised linear models on the hidden manifold dataset, and locates its double-descent peak and phase diagram.
review: draft
---

## What it shows

- Studies the hidden manifold dataset in which the latent vectors $q^\mu$ are i.i.d. standard normal, and give labels $y^\mu = r^0(q^\mu \cdot s^0/\sqrt{D})$ and inputs $x^\mu = \varphi(F^\top q^\mu/\sqrt{D})$ in $\mathbb{R}^d$, with a folding function $\varphi$, and fits a generalised linear predictor by minimising a loss with a ridge penalty (Section 1.1, Eqs. (1.1) to (1.6)).
- Derives, by the replica method, a closed-form expression for the asymptotic generalisation error in the limit in which the input dimension, the latent dimension and the number of samples grow together with their ratios fixed — the source writes them `p`, `d`, `n`, this wiki writes $d$, $D$ and $n$, with the sample ratio $\alpha = n/d$ and the latent ratio $\gamma = D/d$ — as an average over a two-dimensional Gaussian whose covariance is assembled from four order parameters that solve a set of saddle-point equations; the formula is conjectured to be exact and the authors call a rigorous proof a challenge (Section 2.1, Eqs. (2.1) to (2.4)).
- The derivation rests on a replicated Gaussian equivalence theorem, a stronger version of the Gaussian equivalence theorem proved for the model, whose covariances are set by $\kappa_0 = \mathbb{E}[\varphi(z)]$, $\kappa_1 = \mathbb{E}[z\, \varphi(z)]$ and $\kappa_\star^2 = \mathbb{E}[\varphi(z)^2] - \kappa_0^2 - \kappa_1^2$ for a standard normal $z$ (Appendix B, Theorem 1).
- Locates the [[double descent]] peak of the generalisation error: for the square loss at the ratio of features to samples equal to one, where the system of `n` linear equations in `p` unknowns becomes solvable, and for the logistic loss at the value of that ratio where the data become linearly separable, which tends to Cover's $\alpha^\star = 2$ as $n/d \to 0$ (Section 3.1, Figures 2 to 4).
- Reports that orthogonal and deterministic feature matrices (Hadamard, DCT) share the same spectral density and, when properly normalised, the same theoretical prediction as each other, that they outperform Gaussian projections and reach the kernel limit with fewer projections (Section 3.2, Figure 5), and that they separate the data more easily than Gaussian ones (Section 3.2, Figure 4).
- Maps the phase diagram of the model in the plane of the samples per input dimension and the latent ratio: for small $D/d$ a ridge-regularised square loss reaches a low generalisation error even in the over-parametrised regime in which the input dimension exceeds the number of samples, as long as roughly $D \lesssim n$ (Section 3.3, Figures 6 and 7).

> [!notation]
> - $D$ — the latent dimension: the dimension of the manifold the inputs lie on; the source writes it `d`.
> - $F$ — the feature matrix of the generator, in $\mathbb{R}^{D \times d}$: the source writes it as a `d × p` matrix, the transpose of the matrix of the source that named the model.
> - $q^\mu$ — the latent vector of example $\mu$, with i.i.d. standard normal components; the source writes it `c^μ`.
> - $r^0$ — the rule that maps the latent projection to the label; the source writes it `f⁰`, which this wiki reserves for the function a model computes.
> - $s^0$ — the direction of the teacher in the latent space; the source writes it `θ⁰`, which this wiki reserves for the trainable parameters.
> - $\kappa_0$ — the mean of the folding function at a standard normal argument.
> - $\kappa_1$ — the size of the linear part of the folding function at a standard normal argument.
> - $\kappa_\star$ — the size of what is left of the folding function without its mean and its linear part.
> - $\alpha$ — the ratio of samples to input dimension, `n/p` in the source's symbols.
> - $\gamma$ — the ratio of latent to input dimension, `d/p` in the source's symbols.
> - $z$ — a standard normal variable, the argument at which the constants of the folding function are evaluated.
> - $\mu$ — the index of a training example, as in [[Teacher-student regression on Gaussian inputs]].

## Limits

- The replica computation is a non-rigorous heuristic; the authors state that a rigorous derivation remains open and support the formula numerically, with agreement already at dimensions as small as `d = 200` (Section 1, Section 2).
- The learner is a generalised linear model on the inputs, not a trained network: the model contains no feature learning, and the paper lists putting hidden variables into the network as future work (Section 3.3).
- The generalisation formula is stated for folding functions $\varphi$ whose integral over a centred Gaussian vanishes ($\kappa_0 = 0$ in Eq. (2.10) of the source); the applications focus on the square and logistic losses, which are strictly convex, so the optimisation problem has a unique solution (Appendix A.2).