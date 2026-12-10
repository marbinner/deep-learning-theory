---
type: result
summary: In random features regression at a low noise level and with many more features than input dimensions, the expected width of the credible ball around the ridge predictor can be much wider than that predictor's risk.
rigor: empirical
provenance: published
source: "[[baek2023asymptotics]]"
locator: "Section 1 and Section 3.2"
assumes: ["[[Linear target plus a Gaussian process]]", "[[Random features with a Gaussian prior on the readout]]", "[[Inputs uniform on the sphere]]", "[[Number of features much larger than the input dimension]]"]
unreported: [initialization]
quantity: ["[[Posterior predictive variance]]", "[[Out-of-sample prediction risk]]"]
models: ["[[Random features model]]"]
review: draft
---

In [[random features model]] regression, under [[linear target plus a gaussian process]] and [[random features with a gaussian prior on the readout]], with a low noise level and with a number of features that grows much faster than the input dimension, the expected width of the Bayesian credible ball around the ridge predictor can be much wider than the true risk of that predictor. The source states this as one of its findings, and reports in its simulations that the two agree only when the number of samples grows much faster than the model dimensions, a rate of growth its numerical results show to be unreasonable for many learning problems.

```quote
- 2.

In low noise problems, the expected width of the Bayesian credible ball for highly overparameterized models can be much wider than the true risk of the MAP predictor.

- 3.

The expected width of a credible ball asymptotically agrees with the risk when the sample size grows much faster than the model dimensions. Numerical results show the required growth rate of the sample size is unreasonable for many learning problems.
```

## Method

The source plots the expected posterior predictive variance and the risk of the ridge predictor against the ratio of features to input dimension, at several noise levels, and reads the gap between the two curves off the plots.

## Remarks

- This is a statement about the shape of the two quantities, not about a rate: the source gives no constant and no bound on the ratio of the width to the risk.
- It does not contradict [[credible ball width matches the risk at the optimal penalty]], which is a statement about two limits taken one after the other and about the penalty that minimizes the risk.
- The other extreme of sizes is the one in which the credible ball and the risk agree: [[number of samples much larger than the input dimension]].
