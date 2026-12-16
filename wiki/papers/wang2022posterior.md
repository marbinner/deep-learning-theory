---
type: paper
title: "Posterior Collapse of a Linear Latent Variable Model"
authors: [Zihao Wang, Liu Ziyin]
year: 2022
venue: "NeurIPS 2022"
arxiv: "2205.04009"
summary: "Finds the global minima of a linear latent variable model and shows complete posterior collapse occurs when the largest signal is below the prior regularization on the latent mean."
review: draft
---

## What it shows

- A general linear latent variable model with linear encoder and decoder, Gaussian latent and decoder distributions, and a KL weight $\beta$; the objective reduces to a regularized matrix factorization problem (Propositions 1 and 2).

> [!notation]
> - $\beta$ — the weight of the KL term in the objective.
> - $\eta_{\mathrm{dec}}$ — the standard deviation of the Gaussian decoder.
- For fixed encoder variance equal to the prior variance, the global minimum has complete posterior collapse if and only if the largest singular value of the whitened input-target cross-covariance is at most $\sqrt{\beta}\eta_{\mathrm{dec}}$; a partial collapse occurs when some singular directions fall below the threshold (Theorem 1).
- In this setting the effect of $\beta$ is identical to that of the decoder standard deviation, small $\beta$ prevents collapse but can make parameter norms large, and the prior variance does not enter the collapse condition (Section 4.2).
- The paper extends the analysis to learnable encoder variance and learnable decoder variance (Sections 4.3 and 4.4 and Appendix D), and states that the collapse is caused by competition between the likelihood and the regularization of the latent mean (Section 4.5).
- The Hessian at the origin is positive semidefinite if and only if the origin is the global minimum (Theorem 3), so the paper finds no local minimum at the origin that is not global.

## Limits

The theorem concerns the global minimum of a linear Gaussian model, not the trajectory or speed of a training algorithm, and not nonlinear decoders. In the main theorem the encoder variance is fixed to the prior variance; learnable variances are treated separately. The source notes the tradeoff of small $\beta$ or decoder variance for optimization and generalization and reports numerical examples on synthetic regression and MNIST (Sections 4.2 and 5).
