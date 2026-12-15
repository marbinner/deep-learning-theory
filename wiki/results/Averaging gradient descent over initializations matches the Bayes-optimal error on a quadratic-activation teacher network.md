---
type: result
summary: On the noiseless quadratic-activation teacher model, averaging the gradient-descent estimator over initializations drawn from the prior reaches an error consistent with the Bayes-optimal minimum mean square error.
rigor: empirical
provenance: published
source: "[[maillard2024bayes]]"
locator: "Section 5.3, Figure 3"
assumes: ["[[Bayes-optimal setting]]", "[[Teacher known up to its parameters]]", "[[Isotropic Gaussian covariates]]", "[[Width and sample count quadratic]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Independent random initializations]]"]
uses: ["[[Bayes-optimal estimator]]"]
architectures: ["[[Multilayer perceptron]]"]
models: ["[[Teacher-student setup]]"]
supports: ["[[Randomly initialized gradient descent samples the posterior of a quadratic-activation teacher network]]"]
about: ["[[Bayesian prediction after feature learning]]"]
review: draft
---

In the noiseless case ($\Delta = 0$) of the setting of [[maillard2024bayes]] — a one-hidden-layer teacher with a quadratic activation and a matching student, standard Gaussian inputs — the mean squared error reached by [[Gradient descent (definition)|gradient descent]] on the squared training loss, averaged over initializations drawn from the prior, is consistent with the asymptotic minimum mean square error of the [[Bayes-optimal estimator]], where a single run of the same gradient descent is close to twice that error. The source measures this at finite input dimensions $d = 100$ and $d = 200$ with width ratio $\kappa = 1/2$, against the asymptotic minimum mean square error of equation (8) of the source: each run trains to convergence from weights sampled from the prior, the learned matrices are averaged, and the procedure is repeated over initializations and dataset realizations. The source does not state the agreement as a statement in the joint limit of [[width and sample count quadratic]].

```quote
We nevertheless evaluate the average over the initialization of gradient descent and observe that, indeed, the MSE reached this way is consistent with the MMSE. This leads us to conjecture that in the noiseless one-hidden layer neural network with quadratic activation and a target function matching this architecture, randomly-initialized gradient descent samples the posterior despite the problem being non-convex, and hence its average achieves the MMSE.
```

> [!notation]
> - $\Delta$ — the variance of the noise that each hidden unit of the teacher adds to its output; the finding is for $\Delta = 0$.
> - $\kappa$ — the width ratio: the number of hidden units over the input dimension, $m/d$.

## Method

Each averaged run generates one dataset, trains the student several times from starting weights drawn independently from the prior until convergence, forms the matrix $\hat{S}$ of each run and averages those matrices, and repeats the whole procedure over several repetitions (Appendix F.2 of the source). Figure 3 uses 64 initializations with 2 realizations of the dataset, at learning rates 0.2 at $d = 200$ and 0.07 at $d = 100$. The reference is the asymptotic minimum mean square error of [[Bayes-optimal error of a quadratic-activation teacher network]].

## Remarks

- The source's heuristic argument for the conjecture (Section 5.3): the learned matrix lies in the span of the outer products of the training inputs plus one spurious component in the orthogonal complement, which the Bayes-optimal procedure sets to zero; the source calls it "reasonable (although non-trivial) to assume" that averaging over initializations achieves this, and offers the decomposition as an argument for the conjecture as a whole, not a proof.
- Under label noise the source reports that the averaged gradient descent matches the minimum mean square error at small sample complexity, that as the sample size grows the averaged and non-averaged errors coincide above the minimum mean square error (the landscape trivializes), and that regularization does not close the gap and hurts the performance (Section 5.3, Appendix F.2, F.3); this note is the noiseless finding only.
- The finding and its pair — a single run's error near twice the minimum mean square error, [[Randomly initialized gradient descent reaches about twice the Bayes-optimal error on a quadratic-activation teacher network]] — are the empirical basis of [[Randomly initialized gradient descent samples the posterior of a quadratic-activation teacher network]].
