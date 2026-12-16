---
type: result
summary: In fixed-design linear regression with label-invariant augmentation and a full-column-rank augmented design, DAC has no larger excess risk than DA-ERM, by an explicitly bounded nonnegative augmentation-dependent term.
aliases: ["DAC has smaller excess risk than DA-ERM under label-invariant augmentation"]
rigor: proved
kind: theorem
provenance: published
source: "[[yang2022sample]]"
locator: "Theorem 1"
assumes: ["[[Label-invariant augmentation]]", "[[Linear regression (definition)]]", "[[Zero-mean label noise with isotropic covariance]]"]
independent-of: [initialization, algorithm, regime]
about: ["[[Data augmentation theory]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let $n$ samples in ${\mathbb R}^d$ follow $y=X\theta^\star+\varepsilon$, with zero-mean label noise of covariance $\sigma^2 I_n$, and let each sample receive $\alpha$ label-invariant augmented copies. Let $d_{\mathrm{aug}}=\operatorname{rank}(\widetilde{\mathcal A}(X)-\widetilde M X)$ be the number of dimensions perturbed by the augmentation, and suppose the augmented design has full column rank. Data augmentation consistency (DAC) imposes equality of the linear predictor on every original input and its augmented copies. Its excess risk is

$$\mathbb{E}_\varepsilon[\mathcal{E}(\widehat\theta_{\mathrm{dac}})-\mathcal{E}(\theta^\star)]
=\frac{(d-d_{\mathrm{aug}})\sigma^2}{n}.$$

Empirical risk minimization on the augmented data (DA-ERM) has

$$\mathbb{E}_\varepsilon[\mathcal{E}(\widehat\theta_{\mathrm{da\text{-}erm}})-\mathcal{E}(\theta^\star)]
=\frac{(d-d_{\mathrm{aug}}+d_{\mathrm{extra}})\sigma^2}{n},\qquad d_{\mathrm{extra}}\in[0,d_{\mathrm{aug}}].$$

DAC is therefore never worse and is strictly better when $d_{\mathrm{extra}}>0$.

```quote
Theorem 1 (Informal result on linear regression (formally in Theorem 5)). Learning with DAC regularization, we have $\mathbb{E}_{\bm{\epsilon}}\left[L(\widehat{\bm{\theta}}^{dac})-L(\bm{\theta}^{*})\right]=\frac{(d-d_{\textit{aug}})\sigma^{2}}{N}$, while learning with ERM directly on the augmented dataset, we have $\mathbb{E}_{\bm{\epsilon}}\left[L(\widehat{\bm{\theta}}^{da-erm})-L(\bm{\theta}^{*})\right]=\frac{(d-d_{\textit{aug}}+d^{\prime})\sigma^{2}}{N}$, where $d^{\prime}\in[0,d_{\textit{aug}}]$.
```

```figure
id: dac-vs-da-erm-excess-risk
title: Expected excess risk of DAC and DA-ERM against the input dimension *d*
about: The expected fixed-design excess risk of data augmentation consistency (DAC) and of empirical risk minimization on the augmented data (DA-ERM) in linear regression, from Theorem 1 (formal Theorem 5) of Yang, Dong, Ward, Dhillon, Sanghavi and Lei, "Sample Efficiency of Data Augmentation Consistency Regularization" (arXiv:2202.12230): DAC is (d − d_aug)σ²/n and DA-ERM is (d − d_aug + d_extra)σ²/n with d_extra ∈ [0, d_aug], where d is the input dimension, d_aug the number of dimensions perturbed by the augmentation, n the number of original samples and σ the noise standard deviation. Drawn against d from 0 to 30, blank where d < d_aug; the controls are n, σ, d_aug and d_extra, with defaults n = 100, σ = 1, d_aug = 5 and d_extra = 5, at which DA-ERM lies strictly above DAC.
x: input dimension *d* | 0 .. 30
y: expected excess risk | 0 .. 0.35
control: n | number of samples *n* | 100, 200, 500 | 100
control: sigma | label-noise standard deviation *σ* | 0.5 .. 1 step 0.25 | 1
control: daug | perturbed dimensions *d*_aug | 5, 10, 15, 20 | 5
control: dextra | extra term *d*_extra | 0 .. 5 step 0.5 | 5
series: DAC | if(x >= daug, (x - daug) * sigma^2 / n, nan)
series: DA-ERM | if(x >= daug, (x - daug + dextra) * sigma^2 / n, nan)
rule: x = daug | the threshold *d* = *d*_aug
```

> [!notation]
> - $\theta^\star$ — the true coefficient vector.
> - $\widehat\theta_{\mathrm{dac}}$ — the estimator learned with DAC regularization.
> - $\widehat\theta_{\mathrm{da\text{-}erm}}$ — the estimator found by empirical risk minimization on the augmented data.
> - $\mathcal{E}(\theta)$ — the fixed-design excess-risk criterion; the source writes `L` for it.
> - $\varepsilon$ — the zero-mean label-noise vector with covariance $\sigma^2 I_n$.
> - $\alpha$ — the number of augmented copies generated for each original sample.
> - $\widetilde{\mathcal A}(X)$ — the matrix of all original and augmented inputs.
> - $\widetilde M$ — the matrix that repeats each original label across its augmented copies.
> - $d_{\mathrm{aug}}$ — the number of input dimensions perturbed by the augmentation.
> - $d_{\mathrm{extra}}$ — the augmentation-dependent nonnegative term in DA-ERM's excess risk, written with a prime in the source.

## Proof

[[yang2022sample]], Theorem 1 and formal Theorem 5 in Appendix A.1. The proof computes the DA-ERM variance from the projection onto the column space of $\widetilde{\mathcal{A}}(X)$ and the DAC variance from the projection onto $S$, both from the noise covariance $\sigma^2 I_n$.

## Remarks

- The result is a fixed-design theorem: $X$ and its augmentations are conditioned on, and the randomness is the label noise.
- The full-column-rank condition gives a unique least squares solution on the augmented design.
- The source states that a random-design extension has the same order under standard conditions but does not prove it in the paper.
- The strict comparison needs $d_{\mathrm{extra}}>0$; when it is zero, the two formulas coincide.