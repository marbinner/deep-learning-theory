---
type: result
summary: In random features regression, a replica calculation attributes the double descent peak to the variances from label noise and from initialization, while the bias and the sampling variance stay finite.
rigor: heuristic
provenance: published
source: "[[dascoli2020double]]"
locator: "Sections 4 and 5"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Linear model with additive noise]]", "[[Random features model (definition)]]", "[[Gaussian first-layer weights]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
shows: ["[[Double descent]]"]
explains: ["[[Double descent]]"]
models: ["[[Random features model]]"]
review: draft
---

Take the [[Random features model (definition)|random features model]] with ReLU activation and [[Gaussian first-layer weights]], whose coefficients are the [[Exact minimizer of the training objective|exact minimizer]] of the ridge objective, on [[isotropic Gaussian covariates]] whose labels follow a [[linear model with additive noise]] in which the noise is Gaussian, under [[proportional asymptotics]] in the input dimension $d$, the number of features $m$ and the number of samples $n$. The test error splits into a bias and three variances: from the sampling of the training inputs, from the label noise, and from the random first-layer weights, which stand for the initialization. As the ridge penalty goes to zero:

- the label-noise and initialization variances diverge at the interpolation threshold $m = n$ and decrease beyond it;
- the bias and the sampling variance stay finite, show a kink at the threshold, and are constant beyond it.

The peak and the second descent therefore come entirely from the label-noise and initialization variances. Averaging the outputs of $k$ models that are trained on the same data with independent first-layer weights suppresses these two variances, and as $k \to \infty$ the test error is constant beyond the threshold.

## Derivation

In the source, with the replica method of statistical physics, which the authors describe as heuristic and non-rigorous.

## Remarks

[[mei2022generalization]] report that in this model both the bias and the variance peak at the threshold. The authors of the present result attribute the difference to a definition: the bias of [[mei2022generalization]] is computed for fixed random features and so includes what is here the initialization variance.
