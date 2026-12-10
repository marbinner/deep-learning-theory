---
type: result
summary: In the same pool of 2,187 CIFAR-10 networks, the magnitude-aware sharpness measure reaches a Kendall correlation of 0.484 and a granulated coefficient of 0.516, the largest of the families compared.
rigor: empirical
provenance: published
source: "[[jiang2020fantastic]]"
locator: "Sections 4.3 and 4.3.1, Table 3"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Training stops at a fixed cross-entropy]]", "[[Trained by momentum SGD, Adam or RMSProp]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Empirical evaluation of generalization measures]]"]
review: draft
---

In the pool of 2,187 convolutional networks on [[CIFAR-10]] with seven hyperparameters varied, stopped at a training cross-entropy of $0.01$, the source reports that the families of measures built on sharpness rank the [[Generalization gap (definition)|generalization gap]] better than the norm-based measures of [[The spectral norm bound anti-correlates with the generalization gap]]. With $\tau$ Kendall's rank correlation between a generalization measure and the generalization gap over all pairs of models of the pool, and $\Psi$ the same correlation within each hyperparameter axis averaged over the seven axes:

- The magnitude-aware worst-case sharpness measure $1/\delta$ has $\tau = 0.484$ and $\Psi = 0.516$. Here $\delta$ is the largest relative perturbation of the parameters, with each coordinate perturbed by at most $\delta \lvert w_i \rvert + \xi$, under which the training error of the perturbed network stays at most $0.1$.
- The inverse of the magnitude-aware PAC-Bayes scale, $1/\sigma'$, has $\tau = 0.365$ and $\Psi = 0.315$.
- The worst-case sharpness measure with the origin as reference has $\tau = 0.400$ and $\Psi = 0.398$, and the PAC-Bayes measure with the origin as reference has $\tau = 0.293$ and $\Psi = 0.360$.
- The study's noisy oracle, which ranks models by the true gap plus Gaussian noise of standard deviation $0.02$, has $\tau = 0.714$ and $\Psi = 0.487$. The $1/\delta$ measure's granulated coefficient of $0.516$ is above the oracle's $0.487$, while its $\tau$ of $0.484$ is below the oracle's $0.714$.

```quote
While this change did not improve upon the original PAC-Bayesian measures, we observed that simply looking at $1/\alpha^{\prime}$ has surprising predictive power in terms of the generalization which surpasses the performance of oracle 0.02. This measure is very close to what was originally suggested in Keskar et al., (2016).
```

> [!notation]
> - $\tau$ — Kendall's rank correlation between a generalization measure and the generalization gap over all pairs of models of the pool.
> - $\Psi$ — the granulated Kendall coefficient: $\tau$ computed within one hyperparameter axis and averaged over the seven axes.
> - $\delta$ — the largest relative perturbation of each parameter under which the training error of the perturbed network stays at most $0.1$.
> - $\xi$ — a small constant added to the perturbation of each coordinate.

## Method

The measures are computed on the same CIFAR-10 pool as [[The spectral norm bound anti-correlates with the generalization gap]]. A PAC-Bayes measure is the numerator of the bound of McAllester for a Gaussian posterior around the trained parameters, with the prior centred at the origin or at the initialization (Appendix C.3, Eqs. 48 and 49). The worst-case sharpness measure replaces the expected perturbation by the largest perturbation in each coordinate, and takes the same numerator with the parameter norm over the squared perturbation scale (Appendix C.3, Eqs. 51 and 52). The scale $\delta$ or $\sigma$ is the largest number for which the perturbed training error stays at most $0.1$, found by the search procedure of Appendix D (Section 4.3.2). The measures are not the square roots of the bounds, and are not divided by the sample size, as they are in [[dziugaite2020search]]. $\tau$ and $\Psi$ are computed as in the other result of this pool. The numbers are Table 3 of Section 4.3.

## Remarks

- The source states that, mathematically, the worst-case sharpness bound is never smaller than the PAC-Bayes bound, and that it observed the former to have the higher correlation in both $\tau$ and $\Psi$ (Section 4.3).
- The source writes the perturbation magnitude `α'` and the measure `1/α'`; this note writes it $\delta$ and the measure $1/\delta$, since the Greek letter of the source is the slope of a fitted function in another result on the same page. The source describes `α'` in one place as the ratio of the parameter magnitude to the perturbation magnitude and in another as the ratio of the perturbation to the parameter magnitude; the definition in Appendix C.3, which the measure uses, bounds each coordinate's perturbation by `α'` times the coordinate plus the constant, and defines the measure as `1/α'^2` before the square root. The note follows the appendix.
- The source reports that this measure is close to the one of Keskar et al. (Section 4.3.1).
- The source reports that the magnitude-aware bounds themselves did not improve on the original PAC-Bayes measures, and that the predictive power it finds is in the inverse perturbation magnitude rather than in those bounds (Section 4.3.1).
- The dropout axis is the one on which the origin-referenced sharpness measure has a negative correlation, $-0.359$ (Table 3); the pool is the one described in the other result.
- The initialization is not reported by the source.