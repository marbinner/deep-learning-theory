---
type: framework
summary: "The marginal likelihood, posterior averaging, and what they explain about generalization."
home:
  - "[[Frameworks]]"
  - "[[Generalization]]"
prerequisites:
  - "[[Gaussian processes]]"
  - "[[Kernel methods]]"
review: draft
---

> [!claim]
> A prior over the parameters and a likelihood for the labels turn training into a posterior over functions: the prediction of the model is the mean of that posterior and its uncertainty is the width the posterior leaves, and where the model is linear in its parameters, as at the last layer of a network whose earlier layers are fixed, the posterior and its predictive are exact and not approximate.

**Bayesian deep learning** is the reading of a network's parameters as unknowns with a distribution on them: a prior over the parameters before the data, a likelihood for the labels, and the posterior that the two give once the training set is seen. The framework turns training into inference. None of the four papers this page cites sorts what the framework produces into kinds, and this page reads them as producing three: an exact formula for the posterior of a model that is linear in its parameters, the limit of such a formula as the sizes of the problem go to infinity, and a comparison on the benchmarks of a paper of the posterior of an approximate inference method with the point estimate it is built on. That reading is this page's own and no source makes it. What the four papers produce is a statement about the posterior given a training set, and none of them produces a worst-case bound on the error of a network trained by gradient descent.

## The idea

The framework has two moves. The first reads the two halves of an ordinary training objective as the two halves of a log posterior. The regularizer becomes the negative log prior of the parameters and the empirical loss becomes the negative log likelihood of the labels, so that the parameters that minimize the training objective are the [[maximum a posteriori estimate]] of the same posterior that the exponential of the objective normalizes,

$$\mathbb{P}(\theta \mid \mathcal{D}) = \frac{1}{Z} \, \mathbb{P}(\mathcal{D} \mid \theta) \, \mathbb{P}(\theta),$$

where $Z$ is the normalizing constant of the posterior: the probability of the training set under the prior, which is the marginal likelihood of the training set.

![[Laplace approximation]]

The marginal likelihood is the part with no counterpart in training, and it is intractable for a network of any size. It is what lets one model be compared with another rather than tuned on a validation split, and it is also why the posterior itself is out of reach.

The second move is what a posterior is for. The prediction of the framework is not the parameter that maximizes the posterior but the average over it,

$$\mathbb{E}\bigl[ f(x; \theta) \bigr] = \int f(x; \theta) \, \mathbb{P}(\theta \mid \mathcal{D}) \, \mathrm{d}\theta ,$$

and the spread the posterior leaves around that average is a number attached to every input, not a bound on the error.

Neither move computes. The Hessian of the log posterior scales with the square of the number of parameters, so it cannot be formed, and the integral over the parameters cannot be taken. What is left is a family of approximations, and the applied literature of the framework is the choice among them: which parameters get a posterior, which matrix stands in for the Hessian, and how the predictive is computed from the two. [[daxberger2021laplace]] review that choice as four components and put each of them in one library.

The one place where the framework gives something exact rather than approximate is a model that is linear in its parameters. There the posterior is Gaussian and both the prediction and its spread are closed form, which is why the settings in which the framework has been checked are linear in their parameters: [[random features model]] regression, and the last layer of a network whose earlier layers are held fixed.

## A worked example

![[Bayes-optimal error of a quadratic-activation teacher network]]

The example the framework's strongest statement rests on is a teacher that is itself a network, learned from quadratically many samples by a learner that is told everything about the teacher except its weights. Under [[teacher known up to its parameters]] the labels are those of a one-hidden-layer teacher with $m$ hidden units and a quadratic activation: the input is a standard Gaussian vector in $\mathbb{R}^d$, each hidden unit adds Gaussian noise of variance $\Delta$ to its own contribution, and the $m$ contributions are averaged. The learner knows $m$, $\Delta$ and the activation, and knows neither the teacher's weights nor the noise. The posterior of the weights given the training set is then the prior times the likelihood, and the estimator of the [[bayes-optimal setting]] averages over it. In the limit of [[width and sample count quadratic]] its error is a formula: a closed expression in the sample complexity and the width ratio, together with the solution of a scalar equation built from the free convolution of a Marchenko-Pastur law with a semicircle.

Two things in that example are worth reading closely, because they are what the framework can and cannot give.

The error it gives is the error of the best estimator, and the best estimator is not a network trained by gradient descent. It is the posterior mean, and it may not be computable. [[maillard2024bayes]] give a polynomial-time algorithm whose state evolution converges to the Bayes-optimal fixed point in every case they run, at widths of a hundred and of two hundred, and they report in Section 5.3 that randomly initialized gradient descent in the noiseless case reaches an error close to twice the formula's; whether that is the signature of gradient descent sampling the posterior the source conjectures it to be, and leaves open to prove.

The formula is a limit and not a finite problem, and two conjectures stand between the model and it. The source derives the formula twice, once by the replica method, which it calls heuristic, and once by reducing the problem to a matrix denoising problem whose free entropy it computes in Theorem 4.3; the two routes meet at Conjecture 4.1, that the problem has the free entropy of a Gaussian equivalent, and Conjecture 4.2, the free entropy of a matrix generalized linear model.

![[Posterior predictive variance has no interpolation peak]]

The second worked example is the one where the posterior is exact. In [[random features with a gaussian prior on the readout]] regression the ridge penalty of the training objective is the prior on the coefficients and the training error is the likelihood, and the posterior of the coefficients is Gaussian, centred at the ridge predictor. Its predictive variance can then be computed in closed form, and so can its limit. What the source of that limit compares is the width of the posterior against the risk of the predictor it is centred on, and the comparison is negative in one regime: the width can be much wider than the risk.

![[Credible ball can be much wider than the risk]]

The source says what the two quantities are computed from and stops there: the width is computed from the training error, which includes both the approximation error and the variance of the data, and the risk from the approximation error alone on the test set. It notes that the likelihood of the model need not agree with the process that made the labels, and it accounts for the gap in the low noise regime by the phase transition in the optimal penalty rather than by that mismatch. It does not say why the two then differ; that a width taken from the training error tracks that error and not the distance to the target is the reading of this page, and not of the source. The two do agree in the large sample limit, at the penalty that minimizes the risk, and up to the noise variance.

![[Credible ball width matches the risk at the optimal penalty]]

The last example is a measurement rather than a formula. Where the posterior is not exact, the question the framework has to answer is whether its approximation is any good, and the measure of that is calibration: whether a classifier that answers with probability $0.9$ is right nine times in ten.

![[Last-layer Laplace approximation matches deep ensembles on calibration]]

Three of the four examples are about a posterior over a few parameters, and the fourth is about the last layer of a network whose earlier layers are frozen. That is the shape of the framework in practice: the statement is exact or measured where the posterior is over a small number of parameters, and elsewhere it is an approximation whose quality is a measurement.

## What it has explained

### The interpolation threshold is a property of the estimator, not of the posterior

The peak of the [[double descent]] curve is a property of the ridge predictor and its risk, and the posterior that the same training objective defines has no peak of its own. What [[baek2023asymptotics]] show is that the expected posterior predictive variance stays finite as the penalty goes to zero at equal feature and sample ratios, while the risk of the ridge predictor diverges there; and they are careful that this has no operational meaning at any finite size, because of the order in which the limits are taken.

### The marginal likelihood buys hyperparameters without validation data

Because the marginal likelihood is computable for an approximate posterior, the variance of the prior can be tuned by maximizing it, with no validation split, which [[daxberger2021laplace]] give as the more principled alternative to cross-validation. The demonstration that this works in deep learning, and that it can be done jointly with training the maximum a posteriori estimate, is theirs from Immer et al., which they cite for it; the source says the approach is not necessarily feasible for the other approximate inference methods, most of which give no estimate of the marginal likelihood at all.

### Calibration, and its cost

On the benchmarks of [[daxberger2021laplace]], a last-layer Laplace approximation is better calibrated than the network it is fitted to and as well calibrated under distribution shift as a deep ensemble, at a negligible overhead over training that predictor, where a deep ensemble, mean-field variational inference and stochastic gradient Hamiltonian Monte Carlo are between two and five times more expensive. The source reads this as evidence that Bayesian deep learning does not have to be expensive; the measurement is on its own datasets and at its own sizes.

### A finite-width correction to the prior's kernel

The [[neural network gaussian process]] is the exact prior of an infinitely wide network. [[zavatoneveth2022representation]] compute the leading correction to it at finite width, as a series in the inverse width, and report agreement with simulation on deep linear fully connected and convolutional networks; on a three hidden layer rectified linear network with narrow bottlenecks they see the shape their theory predicts for linear networks, and the four point expectation that the correction of a hidden layer kernel needs is not computable in closed form for that activation. The correction to the readout kernel is in closed form; the correction to a hidden layer kernel is a conjecture.

## Where it stops working

- **The posterior is over parameters, and the interesting uncertainty may be elsewhere.** The approximation that scales to a real network, the [[last-layer laplace approximation]], holds every earlier layer at its fitted value, so that the posterior is a posterior over the output layer of a model that is linear in its parameters, for which the Hessian and the linearized predictive are exact. What that leaves out is not something the source names: it is this page's reading that the spread over which features the data have is a spread no posterior over the last layer can carry.
- **The Hessian is replaced, and the replacement is not the Hessian.** The [[generalized gauss-newton posterior covariance]] is positive semi-definite by construction, so a posterior built on it has no negative curvature to represent, and it is still quadratically large, so it needs a factorization of its own. [[daxberger2021laplace]] report that the empirical Fisher approximation does better on out-of-distribution detection and the generalized Gauss-Newton approximation does better in distribution.
- **The limits do not commute, and the framework's cleanest statement lives in the order the source picks.** The finiteness of the posterior variance at the interpolation threshold has no operational meaning at any finite size, as [[baek2023asymptotics]] say, and the credible ball is much wider than the risk at the sizes that matter. A statement about the width of a posterior is not a statement about the error of the predictor, and the two agree only in a limit taken in a particular order.
- **The prior has to be right, and the check is unavailable at the scale where it matters.** The Bayes-optimal error is the error of a learner told the distribution of the answer; the teacher of [[maillard2024bayes]] is a network with a quadratic activation, Gaussian inputs and a single hidden layer, and the source lists each of these as a limit of the work. Two conjectures stand between the model and its formula. Nothing in the framework tells a practitioner whether the prior of a real network is close to the one that would make the posterior mean the best estimator.
- **The corrections at finite width are a series, not a bound.** [[zavatoneveth2022representation]] say that their perturbation series may not rigorously be an asymptotic series and that their method yields no quantitative bounds for the width-dependence of the terms; the general form of the correction to a hidden layer kernel is conjectured and not proved.
- **What training does is outside the framework.** Every statement above is about a posterior given a training set, and none is about the run that produced the point estimate the posterior is centred on. Whether gradient descent on a network's training objective approximates sampling from its posterior is, in [[maillard2024bayes]], left open.
