---
type: paper
title: "Generalization, memorization, and overfitting for diffusion models trained in the lazy high-dimensional regime"
authors: [Hugo Latourelle-Vigeant, Sinho Chewi, Aram-Alexandre Pooladian, John Sous, Theodor Misiakiewicz]
year: 2026
venue: "arXiv preprint"
arxiv: "2608.23938"
summary: "An exact theory of gradient flow on kernel denoising score matching in the proportional regime, which separates a phase that generalizes, one that overfits without memorizing and one that memorizes."
review: draft
---

## What it shows

- In the proportional regime $n \asymp d$, with the data distribution centred, of covariance $\Sigma$ and satisfying a log-Sobolev inequality, and for an inner-product kernel whose profile is smooth, the training and test risks of gradient flow on kernel denoising score matching are within a vanishing term of explicit deterministic equivalents at every training time $t\le d^{1+\beta}$ with $\beta<1/6$; at larger times the error bound grows like $(1+t/d)^{3}d^{\varepsilon-1/2}$ (Theorem 1). The equivalents are computed from the spectrum of the sample covariance through a matrix-valued measure.
- The trajectory has three phases. At a training time of order $d$ the estimator is a spectral shrinkage of the sample covariance that generalizes; its test risk is smallest there, and past it the fit overshoots and the model forgets the covariance (Section 3.2). At polynomial training times the training loss vanishes while the population risk stays at the risk of the pure-noise score, so the model overfits without memorizing (Theorem 2, Section 3.3). Only at super-polynomial times does gradient flow reach the empirical Bayes denoiser, which memorizes the training samples (Theorem 3, Section 3.4).
- Under Assumptions 2 and 5, gradient flow from zero initialization converges to the empirical Bayes denoiser as the training time goes to infinity, for any $d$ and $n$ (Proposition 4).
- For a training schedule whose time is at most a power of the dimension just above one, the reverse process driven by the fitted score is indistinguishable in Kullback–Leibler divergence from the process driven by a linearized score (Theorem 4). The generated distribution is therefore approximately Gaussian, with a covariance given by an explicit deterministic equivalent that depends on the data only through $\Sigma$ (Theorem 5, Section 4.3).

## Limits

- The theory is for kernel denoising score matching, the lazy-training limit of a wide network. It does not cover feature learning, and it shows that at proportional scales a lazy diffusion model can generate at most a Gaussian approximation to the data (Section 1.2.2).
- The estimator is gradient flow from zero initialization at each noise level, with an independent model at each level. It idealizes stochastic gradient descent with fresh noise at every step, and the paper develops a parallel theory for a ridge penalty in Appendix A.
- The data condition is a log-Sobolev inequality; the estimator depends on the data only through its covariance, so the theory says nothing about how higher-order structure is learned.
- The pathwise linearization needs the training time to be at most $d^{1+1/6}$, which the paper says is an artefact of the proof and expects to hold more broadly (Section 4.2).
- The paper gives no theorem for a trained deep network, and its Gaussian law is a statement about the lazy regime, not about diffusion models trained in practice.

> [!notation]
> - $\beta$ — the exponent by which the training time may exceed the dimension at the end of the regime in which the bound of Theorem 1 vanishes, with $\beta<1/6$.
> - $\varepsilon$ — a positive constant that can be taken arbitrarily small in the bound of Theorem 1.
