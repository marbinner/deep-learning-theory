---
type: paper
title: "Predictive Latents for Autoregressive Language Models: Possibility, Gauge, and Obstruction"
authors: ["Yuzhou Hong"]
year: 2026
venue: "arXiv preprint arXiv:2610.28540"
arxiv: "2610.28540"
summary: "Separates token, teacher-forced latent, and open-loop latent risks, showing a full-rank predictive sufficient statistic is identified only up to invertible gauge and giving collapse and drift obstructions."
review: draft
---

## What it shows

- Defines a predictive sufficient statistic of a stationary token process as a finite-dimensional statistic of the past from which the Bayes next-token posterior is almost surely a measurable function, along with token risk, teacher-forced latent risk, and open-loop rollout risk (Section 3, Definition 1, and Section 4, Definition 4).
- Shows that if the Bayes next-token posterior is a function of a $k$-dimensional predictive sufficient statistic with positive-definite covariance, a width-$k$ latent achieves Bayes token risk; if $T_{\tau+1}=FT_\tau+\varepsilon_{\tau+1}$ with the residual having zero conditional mean given the past, the unique linear least-squares transition is the conditional expectation $f_\star(T)=FT$ (otherwise the unique linear minimizer is $W_\star T$ with $W_\star=\mathbb{E}[T_{\tau+1}T_\tau^\top]\mathbb{E}[T_\tau T_\tau^\top]^{-1}$), and transforming the statistic by an invertible matrix conjugates the transition and leaves the minimal token risk unchanged (Theorem 5).
- Shows the unembedding gauge: multiplying the latent and the unembedding by inverse invertible matrices leaves every softmax token distribution and the token risk unchanged, and conjugates the optimal latent transition (Theorem 11).
- Gives obstructions: a constant latent has zero teacher-forced and open-loop latent risk while its best token risk is the marginal entropy (Theorem 12); a posterior not measurable from the latent leaves every readout strictly above Bayes token risk (Theorem 13); and a latent containing a predictive sufficient block plus an independent random-walk direction can attain Bayes token risk while its open-loop risk grows linearly with the horizon (Theorem 14).

> [!notation]
> - $T_\tau$ — the predictive sufficient statistic at time $\tau$.
> - $F$ — the linear transition matrix in the stated linear evolution.
> - $\varepsilon_{\tau+1}$ — the transition residual.
> - $f_\star$ — the unique linear least-squares transition.
> - $W_\star$ — the population linear least-squares transition matrix.
> - $\tau$ — integer time index.

## Limits

- The results are for a stationary process on a finite alphabet and are existence and statistical statements about predictive sufficient statistics; they do not analyse whether a transformer trained by gradient descent learns such a statistic.
- The author states that the paper does not claim the teacher-forced latent risk should replace next-token cross-entropy as a pretraining loss and separates certificates from consistency of next-token cross-entropy (Remark 3).
- The impossibility results of Theorems 12-14 show failures of latent certificates under stated conditions; they do not rule out recovery of a minimal predictive state by additional conditions or training objectives.
