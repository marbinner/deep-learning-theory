---
type: conjecture
summary: In the noiseless quadratic-activation teacher model, randomly initialized gradient descent samples the posterior over weights despite the non-convexity, and its average over initializations achieves the Bayes-optimal error.
status: open
provenance: published
source: "[[maillard2024bayes]]"
locator: "Section 5.3"
assumes: ["[[Bayes-optimal setting]]", "[[Teacher known up to its parameters]]", "[[Isotropic Gaussian covariates]]", "[[Width and sample count quadratic]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Initialization drawn from the prior of the Bayes-optimal setting]]"]
uses: ["[[Bayes-optimal estimator]]"]
architectures: ["[[Multilayer perceptron]]"]
models: ["[[Teacher-student setup]]"]
about: ["[[Bayesian prediction after feature learning]]"]
review: draft
---

In the noiseless case ($\Delta = 0$) of the teacher-student setting of [[maillard2024bayes]] — a one-hidden-layer teacher with $m$ hidden units and a quadratic activation, standard Gaussian inputs, teacher weights drawn i.i.d. from the prior — and with the student of the same architecture trained by [[Gradient descent (definition)|gradient descent]] on the squared training loss from an initialization drawn from the prior, the following holds: gradient descent samples the posterior over weights given the training set, even though the problem is non-convex, and therefore its average over initializations achieves the [[Bayes-optimal estimator]]'s minimum mean square error. The source states the conjecture in these words — the noiseless one-hidden-layer quadratic-activation teacher with a matching student, gradient descent from the prior — and does not name a scaling limit; the minimum mean square error it is compared with is the one of [[width and sample count quadratic]], the regime in which that estimator's formula is defined.

The evidence the source reports for the conjecture is empirical, in Figure 3 of its Section 5.3, an analogy with a relation known in high-dimensional generalized linear regression, and a heuristic argument: the mean squared error reached by a single run of randomly initialized gradient descent is close to exactly twice the asymptotic minimum mean square error of the Bayes-optimal estimator, a factor of two known to hold between the Gibbs estimator — weights drawn uniformly from the posterior — and the Bayes-optimal estimator in that regression; and the average of the gradient-descent estimator over initializations drawn from the prior is consistent with the minimum mean square error. The heuristic argument is a representer-theorem-style decomposition: it writes the learned matrix in the span of the outer products of the training inputs plus one spurious component in the orthogonal complement, which the Bayes-optimal procedure sets to zero, and the source calls it "reasonable (although non-trivial) to assume" that averaging over initializations achieves this — an argument it offers but does not prove. The source leaves the theoretical analysis of the gradient-descent properties it discovered numerically for future work (Section 6).

```quote
In the noiseless case, $\Delta=0$, we very remarkably observe that the MSE reached by gradient descent is very close to exactly twice larger than the asymptotic MMSE. Such a relation is known in high-dimensional generalized linear regression to hold between the Gibbs estimator, where test error is evaluated for weights that are sampled uniformly from the posterior, and the Bayes-optimal estimator that averages over the weights sampled from the posterior [...] In general, there is no reason why the randomly initialized gradient descent should be able to sample the posterior measure. We nevertheless evaluate the average over the initialization of gradient descent and observe that, indeed, the MSE reached this way is consistent with the MMSE. This leads us to conjecture that in the noiseless one-hidden layer neural network with quadratic activation and a target function matching this architecture, randomly-initialized gradient descent samples the posterior despite the problem being non-convex, and hence its average achieves the MMSE.
```

> [!notation]
> - $\Delta$ — the variance of the noise that each hidden unit of the teacher adds to its output; the conjecture is stated for $\Delta = 0$.
> - $\alpha$ — the sample complexity: the number of training samples per squared input dimension, $n/d^2$.

## Remarks

- The conjecture is about one setting: the noiseless quadratic-activation teacher of [[maillard2024bayes]], the architecture the learner assumes, Gaussian inputs and i.i.d. random teacher weights, and gradient descent run to convergence from the prior. The source states the setting in Section 2 and names its own limits in Section 6: the limit of large dimensions, extensive width and a quadratic number of samples, with a rigorous treatment left to an extended version of the work and the theoretical analysis of the gradient-descent properties left to future work.
- The setting of the conjecture is the same as that of [[Bayes-optimal error of a quadratic-activation teacher network]], whose formula the minimum mean square error in the statement is: the conjecture compares the output of gradient descent with that estimator.
- Under label noise the source observes a gap between the gradient-descent error and the minimum mean square error even after averaging over initializations or adding regularization (Section 5.3 and Appendix F.3), so the conjecture is stated for the noiseless case only.
- This page reads the conjecture as the teacher-student form of the question [[SGD as a Bayesian sampler]] asks in general: whether the distribution over functions a trained network expresses is the Bayesian posterior. No cited paper draws this connection. The wiki's measurement of that question on real datasets is [[SGD finds functions in proportion to their Bayesian posterior]], and its exact-in-the-quadratic-approximation counterpart is [[Preconditioned constant-step-size SGD samples the Gaussian posterior]]; neither covers a non-convex teacher-student model trained to convergence by full-batch gradient descent.
