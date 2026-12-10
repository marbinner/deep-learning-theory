---
type: result
summary: The smallest classification error that any classifier can attain on a two-cluster Gaussian mixture has a closed form in the high-dimensional limit, and it is bounded away from zero when the clusters overlap.
rigor: proved
kind: proposition
provenance: published
source: "[[mignacco2020role]]"
locator: "Section II.2, Eq. (19), Appendix B"
models: ["[[Gaussian mixture classification]]"]
assumes: ["[[Gaussian mixture classification task]]", "[[Proportional asymptotics]]"]
independent-of: [architecture, initialization, objective, algorithm]
quantity: ["[[Classification error]]"]
review: draft
---

Consider the two-cluster [[Gaussian mixture classification task]], with a fraction $\rho$ of the examples in the cluster labelled $+1$ and noise variance $\nu$, and let $\varepsilon$ be the [[Classification error|classification error]] of the best classifier of the task, the smallest error that any classifier can attain on it. In the limit [[Proportional asymptotics|in which the input dimension and the number of samples grow together]] with $d/n\to\gamma$, that smallest error is

$$\varepsilon_{\mathrm{BO}}=\rho\,Q\!\left(\frac{1+\tfrac{\nu}{2}(1+\nu\gamma)\log\frac{\rho}{1-\rho}}{\sqrt{\nu(1+\nu\gamma)}}\right)+(1-\rho)\,Q\!\left(\frac{1-\tfrac{\nu}{2}(1+\nu\gamma)\log\frac{\rho}{1-\rho}}{\sqrt{\nu(1+\nu\gamma)}}\right),$$

where $Q$ is the Gaussian tail function: the probability that a standard normal variable exceeds its argument.

> [!notation]
> - $\rho$ — the fraction of the training examples in the cluster labelled $+1$.
> - $Q$ — the Gaussian tail function: the probability that a standard normal variable exceeds its argument.

```quote
This computation yields

$$\varepsilon_{\rm{gen}}^{\rm BO}=\rho Q\Big(\frac{m_{\rm BO}+b_{\rm BO}}{\sqrt{\Delta q_{\rm BO}}}\Big)+(1-\rho)Q\Big(\frac{m_{\rm BO}-b_{\rm BO}}{\sqrt{\Delta q_{\rm BO}}}\Big),$$

(19)

where $m_{BO}=q_{\rm BO}=\tfrac{\alpha}{\Delta+\alpha}$ and $b_{BO}=\tfrac{\Delta}{2}\log\tfrac{\rho}{1-\rho}$. This formula is derived in the Appendix B. The case $\rho=1/2$ was also discussed in [22, 4].
```

## Proof

In the source, Appendix B. The posterior distribution of a new label given the training set and the known generative model is computed exactly, the integral over the unknown centroid is Gaussian and gives the posterior rule, and the probability that this rule errs is evaluated in the limit. The source writes the ratio of samples to dimension as `\alpha` and the noise variance as `\Delta`; this note writes $\gamma$ for the reciprocal ratio $d/n$ and $\nu$ for the noise variance, and substitutes the reciprocal of the source's `\alpha` in its formula. The overlap `m_{BO}` and the length `q_{BO}` of the source are both $1/(1+\nu\gamma)$, and the bias `b_{BO}` is $\frac{\nu}{2}\log\frac{\rho}{1-\rho}$, which gives the form stated here.

## Remarks

- **What is bounded away from zero.** When the clusters overlap, $\nu>0$, the argument of $Q$ is finite, so the error is positive: even a classifier that knows the generative model misclassifies a fraction of the points. This is the regime the source studies, and it is why the model has a non-trivial Bayes-optimal error.
- **What the error does not depend on.** It is the minimum over every classifier, so it holds whatever the architecture, the algorithm, the initialization and the objective; only the distribution of the data and the labels enters.
- **The symmetric case.** At $\rho=1/2$ the logarithm vanishes and the two terms are equal, so the error is $Q\bigl(1/\sqrt{\nu(1+\nu\gamma)}\bigr)$.
- **The source's derivation.** The source computes the posterior rule and calls the resulting error the Bayes-optimal one (Section II.2). It notes that the case of equally sized clusters was discussed in earlier work, and it extends the formula to unequal cluster sizes.
