---
type: result
summary: In fixed-design linear regression with label-invariant augmentation and a full-column-rank augmented design, DAC has smaller excess risk than DA-ERM by an explicitly bounded augmentation-dependent term.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2022sample]]"
locator: "Theorem 1"
assumes: ["[[Label-invariant augmentation]]", "[[Linear regression (definition)]]", "[[Gaussian label noise]]"]
independent-of: [initialization, algorithm, regime]
about: ["[[Data augmentation theory]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let $n$ samples in ${\mathbb R}^d$ follow $y=X\theta^\star+\varepsilon$, with conditional Gaussian label noise of variance $\sigma^2$, and let each sample receive $\alpha$ label-invariant augmented copies. Let $d_{\mathrm{aug}}=\operatorname{rank}(\widetilde{\mathcal A}(X)-\widetilde M X)$ be the number of dimensions perturbed by the augmentation, and suppose the augmented design has full column rank. Data augmentation consistency (DAC) imposes equality of the linear predictor on every original input and its augmented copies. Its excess risk is

$$\mathbb{E}_\varepsilon[\mathcal{E}(\widehat\theta_{\mathrm{dac}})-\mathcal{E}(\theta^\star)]
=\frac{(d-d_{\mathrm{aug}})\sigma^2}{n}.$$

Empirical risk minimization on the augmented data (DA-ERM) has

$$\mathbb{E}_\varepsilon[\mathcal{E}(\widehat\theta_{\mathrm{da\text{-}erm}})-\mathcal{E}(\theta^\star)]
=\frac{(d-d_{\mathrm{aug}}+d_{\mathrm{extra}})\sigma^2}{n},\qquad d_{\mathrm{extra}}\in[0,d_{\mathrm{aug}}].$$

DAC is therefore never worse and is strictly better when $d_{\mathrm{extra}}>0$.

```quote
Theorem 1 (Informal result on linear regression (formally in Theorem 5)). Learning with DAC regularization, we have $\mathbb{E}_{\bm{\epsilon}}\left[L(\widehat{\bm{\theta}}^{dac})-L(\bm{\theta}^{*})\right]=\frac{(d-d_{\textit{aug}})\sigma^{2}}{N}$, while learning with ERM directly on the augmented dataset, we have $\mathbb{E}_{\bm{\epsilon}}\left[L(\widehat{\bm{\theta}}^{da-erm})-L(\bm{\theta}^{*})\right]=\frac{(d-d_{\textit{aug}}+d^{\prime})\sigma^{2}}{N}$, where $d^{\prime}\in[0,d_{\textit{aug}}]$.
```

> [!notation]
> - $\theta^\star$ — the true coefficient vector.
> - $\widehat\theta_{\mathrm{dac}}$ — the estimator learned with DAC regularization.
> - $\widehat\theta_{\mathrm{da\text{-}erm}}$ — the estimator found by empirical risk minimization on the augmented data.
> - $\mathcal{E}(\theta)$ — the fixed-design excess-risk criterion; the source writes `L` for it.
> - $\varepsilon$ — the Gaussian label-noise vector.
> - $\alpha$ — the number of augmented copies generated for each original sample.
> - $\widetilde{\mathcal A}(X)$ — the matrix of all original and augmented inputs.
> - $\widetilde M$ — the matrix that repeats each original label across its augmented copies.
> - $d_{\mathrm{aug}}$ — the number of input dimensions perturbed by the augmentation.
> - $d_{\mathrm{extra}}$ — the augmentation-dependent nonnegative term in DA-ERM's excess risk, written with a prime in the source.

## Proof

[[yang2022sample]], Theorem 1 and formal Theorem 5 in Appendix A.1. The proof projects the DAC estimator onto the subspace of parameters invariant under the augmentation difference and computes the Gaussian-noise variance of the two projections.

## Remarks

- The result is a fixed-design theorem: $X$ and its augmentations are conditioned on, and the randomness is the label noise.
- The full-column-rank condition gives a unique least squares solution on the augmented design.
- The source states that a random-design extension has the same order under standard conditions but does not prove it in the paper.
- The strict comparison needs $d_{\mathrm{extra}}>0$; when it is zero, the two formulas coincide.