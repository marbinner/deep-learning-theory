---
type: result
summary: In an overparameterized Gaussian linear regression with five training samples, exact inference shows a cold posterior effect under misspecified likelihood or prior and a warm posterior effect under another misspecification.
rigor: empirical
provenance: published
source: "[[zhang2024if]]"
locator: "Section 4, Figure 1 and Appendix C.1"
assumes: ["[[Overparameterized Bayesian linear regression on Fourier features]]", "[[Centred Gaussian prior on the parameters]]", "[[Gaussian likelihood for linear regression]]", "[[Exact Gaussian posterior inference]]"]
models: ["[[Linear regression]]"]
shows: ["[[Cold posterior effect]]"]
unreported: [architecture]
review: draft
---

In an overparameterized Bayesian linear regression model on Fourier features with five training samples, exact posterior inference can show a cold posterior effect when the prior or the likelihood is misspecified. A differently misspecified likelihood produces a warm posterior effect, in which the Bayes loss decreases when the inverse temperature falls below one.

```quote
Model misspecification, CPE, and underfitting: Prior and/or likelihood misspecification can lead Bayesian methods to both underfitting or overfitting. Both cases have been widely discussed in the literature (Domingos, 2000; Immer et al., 2021; Kapoor et al., 2022). We illustrate this using a Bayesian linear regression model: Figures 1(c) and 1(d) show how the Bayesian posterior underfits due to likelihood and prior misspecification, respectively. On the other hand, Figure 1(b) illustrates a scenario where likelihood misspecification can perfectly lead to overfitting as well, giving rise to what we term a “warm” posterior effect (WPE), i.e., there exists other posteriors ($p^{\lambda}$ with $\lambda<1$) with lower testing loss, which, at the same time, also have higher training loss due to Theorem 2.
```

## Method

The source samples scalar inputs uniformly from $[-1,1]$, maps them to a ten-dimensional Fourier basis for the data-generating process, and generates labels from a normal distribution with mean equal to the sum of the features and variance one (Appendix C.1). Every training set has five samples; four Gaussian model settings are compared: no misspecification, a likelihood with variance 0.15, a likelihood with variance 3.0, and a prior with variance 0.5 instead of 2 (Appendix C.1). In the Misspecified likelihood I setting the model uses a Fourier basis of order 20 rather than the ten-dimensional data-generating basis (Appendix C.1). Both likelihood and prior are Gaussian, so the tempered posterior predictive has a closed form; the source computes the empirical Gibbs loss and the Bayes loss on 10,000 samples as functions of the inverse temperature and reports their derivatives (Appendix C.1, Figures 1 and 4).

## Remarks

- The source calls the warm posterior effect a case where a tempered posterior improves test loss while increasing training loss, consistent with the monotonicity of the empirical Gibbs loss in Theorem 2.
