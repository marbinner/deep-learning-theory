---
type: result
summary: In random features regression, a replica calculation attributes the double descent peak to the variances from label noise and from initialization, while the bias and the sampling variance stay finite.
rigor: heuristic
provenance: published
source: "[[dascoli2020double]]"
locator: "Sections 4 and 5"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Linear target]]", "[[Gaussian label noise]]", "[[Random features model (definition)]]", "[[Gaussian first-layer weights]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
shows: ["[[Double descent]]"]
explains: ["[[Double descent]]"]
models: ["[[Random features model]]"]
review: draft
---

Take the [[Random features model (definition)|random features model]] with ReLU activation and [[Gaussian first-layer weights]], whose coefficients are the [[Exact minimizer of the training objective|exact minimizer]] of the ridge objective, on [[isotropic Gaussian covariates]] whose labels are the values of a [[Linear target|linear target]] plus [[Gaussian label noise|additive Gaussian noise]], under [[proportional asymptotics]] in the input dimension $d$, the number of features $m$ and the number of samples $n$. With the Bayes error set to zero, the test error splits into a bias and three variances: from the sampling of the training inputs, from the label noise, and from the random first-layer weights, which stand for the initialization. As the ridge penalty goes to zero:

- the label-noise and initialization variances diverge at the interpolation threshold $m = n$ and decrease beyond it;
- the bias and the sampling variance stay finite, show a kink at the threshold, and are constant beyond it.

The peak and the second descent therefore come entirely from the label-noise and initialization variances. Averaging the outputs of $k$ models that are trained on the same data with independent first-layer weights suppresses the divergence of these two variances at the interpolation threshold as $1/k$, and as $k \to \infty$ the test error remains constant beyond the threshold.

```quote
When $K$ is sent to infinity, the test error remains constant beyond the interpolation threshold. [...] The peak at the interpolation threshold
is completely due to noise and initialization variance, which both diverge at vanishing regularization. In contrast,
the sampling variance and the bias remain finite and exhibit a phase transition at $P=N$, which is revealed by a kink at vanishing regularization. [...] In the overparametrized regime, the sampling variance and the bias do not vary substantially (they remain constant for vanishing regularization). The decrease of the test error is entirely due to the decrease of the noise and initalization variances for $P\!>\!N$. [...] These equations show that ensembling only affects the noise and initialization variances. In both cases, their divergence at the interpolation threshold (due to $\Psi_{2}^{v},\Psi_{3}^{v}$) is suppressed as $1/K$, see figure 6 for an illustration.
```

## Derivation

In the source, with the replica method of statistical physics, which the authors describe as heuristic and non-rigorous.

## Remarks

[[mei2022generalization]] report that in this model both the bias and the variance peak at the threshold. The authors of the present result attribute the difference to a definition: the bias of [[mei2022generalization]] is computed for fixed random features and so includes what is here the initialization variance.
