---
type: result
summary: On the noiseless quadratic-activation teacher model, randomly initialized gradient descent reaches a test error close to exactly twice the Bayes-optimal error.
rigor: empirical
provenance: published
source: "[[maillard2024bayes]]"
locator: "Section 5.3, Figure 3 (left)"
assumes: ["[[Bayes-optimal setting]]", "[[Teacher known up to its parameters]]", "[[Isotropic Gaussian covariates]]", "[[Width and sample count quadratic]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Initialization drawn from the prior of the Bayes-optimal setting]]"]
uses: ["[[Bayes-optimal estimator]]"]
architectures: ["[[Multilayer perceptron]]"]
models: ["[[Teacher-student setup]]"]
supports: ["[[Randomly initialized gradient descent samples the posterior of a quadratic-activation teacher network]]"]
about: ["[[Bayesian prediction after feature learning]]"]
review: draft
---

In the noiseless case ($\Delta = 0$) of the setting of [[maillard2024bayes]] — a one-hidden-layer teacher with a quadratic activation and a matching student, standard Gaussian inputs — [[Gradient descent (definition)|gradient descent]] minimizing the squared training loss from an initialization drawn from the prior reaches a test error close to exactly twice the asymptotic minimum mean square error of the [[Bayes-optimal estimator]]. The source measures this at finite input dimensions $d = 100$ and $d = 200$ with width ratio $\kappa = 1/2$, averaged over 32 realizations of the dataset, against the asymptotic minimum mean square error of equation (8) of the source; it does not state the factor of two as a statement in the joint limit of [[width and sample count quadratic]]. The source notes that the same factor of two is known to hold in high-dimensional generalized linear regression between the Gibbs estimator — test error evaluated for weights sampled uniformly from the posterior — and the Bayes-optimal estimator.

```quote
In the noiseless case, $\Delta=0$, we very remarkably observe that the MSE reached by gradient descent is very close to exactly twice larger than the asymptotic MMSE. Such a relation is known in high-dimensional generalized linear regression to hold between the Gibbs estimator, where test error is evaluated for weights that are sampled uniformly from the posterior, and the Bayes-optimal estimator that averages over the weights sampled from the posterior [...] In general, there is no reason why the randomly initialized gradient descent should be able to sample the posterior measure.
```

> [!notation]
> - $\Delta$ — the variance of the noise that each hidden unit of the teacher adds to its output; the finding is for $\Delta = 0$.
> - $\kappa$ — the width ratio: the number of hidden units over the input dimension, $m/d$.

## Method

The source trains the student by full-batch gradient descent on the squared training loss (its equation (7), run with zero regularization, Appendix F.2), initialized from the prior, iterating until convergence, and averages the mean squared error over realizations of the dataset: 32 realizations for a single initialization, with learning rates 0.2 at $d = 200$ and 0.07 at $d = 100$ (Figure 3, left). The comparison is against the asymptotic minimum mean square error of [[Bayes-optimal error of a quadratic-activation teacher network]], the continuous line of Figure 3, which the source gives by its equation (8).

## Remarks

- The finding is one of a pair: the second half is that averaging the gradient-descent estimator over initializations drawn from the prior matches the minimum mean square error, which is [[Averaging gradient descent over initializations matches the Bayes-optimal error on a quadratic-activation teacher network]]. The two together are the empirical basis of [[Randomly initialized gradient descent samples the posterior of a quadratic-activation teacher network]].
- The source reports the finding at one width ratio, $\kappa = 1/2$, at two input dimensions; it does not report whether the factor of two depends on $\kappa$ or on the width, and the figure's sizes are finite rather than asymptotic.
- Under label noise the source reports that the averaged gradient descent stays above the minimum mean square error, and that above a sample complexity of about $\alpha \gtrsim 0.3$ every initialization of gradient descent converges to the same point, so that the gradient-descent and averaged curves collapse (Figure 3, right); regularization does not close the gap and, the source reports, hurts the performance (Appendix F.2, F.3). This note is the noiseless finding only.
