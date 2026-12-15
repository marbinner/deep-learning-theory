---
type: open-problem
summary: "In a nonlinear teacher-student model, when do posterior averaging and training an ensemble by gradient descent learn the same features?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> In a teacher-student model in which the learner's features adapt to the data, does training by gradient descent — and an ensemble of runs averaged over their initializations — end at the same function the Bayes-optimal estimator averages the posterior to, and under what conditions on the noise, the architecture and the sample size?

## The question

[[maillard2024bayes]] state the question as a conjecture, in the one nonlinear model where they could measure both sides: a one-hidden-layer teacher with a quadratic activation, standard Gaussian inputs, and a student of the same architecture trained by full-batch gradient descent from an initialization drawn from the prior, in the limit where the width grows like the input dimension and the sample count like its square. In the noiseless case the source conjectures that randomly initialized gradient descent samples the posterior over weights despite the problem being non-convex, and that its average over initializations therefore achieves the minimum mean square error of the [[Bayes-optimal estimator]]:

![[Randomly initialized gradient descent samples the posterior of a quadratic-activation teacher network]]

The conjecture is stated for the noiseless quadratic-activation teacher only. What is missing for a question that reaches beyond it is a statement of what replaces posterior averaging when the posterior no longer describes the outcome of training: under label noise the source's own measurements show the average over initializations falling above the minimum mean square error (Section 5.3 and Appendix F.3 of [[maillard2024bayes]]), and no source the page lists says what the ensemble converges to there. The question this page asks is that missing statement: when do the two procedures — averaging the posterior, and averaging an ensemble trained by gradient descent — learn the same features, and when do they not?

## What is known

What is known divides into three strands: the model in which the two sides can both be computed, the measurements on real datasets that connect training with the posterior, and the exact statements about what training's noise does in a quadratic model. The page's table groups the statements by the model system and architecture they hold for.

**The model where both sides are computed.** [[maillard2024bayes]] compute the Bayes-optimal error of the quadratic-activation teacher in closed form, and compare it with what gradient descent reaches:

![[Bayes-optimal error of a quadratic-activation teacher network]]

The comparison is the content of the conjecture above, and the two measurements behind it are empirical findings of the same paper:

![[Randomly initialized gradient descent reaches about twice the Bayes-optimal error on a quadratic-activation teacher network]]

![[Averaging gradient descent over initializations matches the Bayes-optimal error on a quadratic-activation teacher network]]

The source notes that the same factor of two is known in high-dimensional generalized linear regression between the Gibbs estimator — the error of weights sampled uniformly from the posterior — and the Bayes-optimal estimator that averages over them. What the model does not settle is the noisy case, where the source measures that the averaged ensemble stays above the minimum mean square error, that regularization does not close the gap, and that above a sample complexity of about $0.3$ every initialization of gradient descent reaches the same function up to the symmetries of the problem, so that the averaged and non-averaged errors coincide (Section 5.3, Figure 3 right).

**The stochastic dynamics that does sample the posterior.** In the same model, [[martin2026gradient]] analyze the Langevin dynamics — the gradient flow of the regularized empirical loss plus Gaussian noise at an inverse temperature $\beta$ — and show that at the Bayes-optimal temperature $\beta = \alpha/\Delta$, with the $\ell_2$ penalty matched to the prior, its stationary measure at long times is the Bayes-optimal posterior of [[maillard2024bayes]]:

![[Langevin dynamics at the Bayes-optimal temperature samples the posterior of a quadratic-activation teacher network]]

> [!notation]
> - $\beta$ — the inverse temperature of the noise of the Langevin dynamics: the strength of the noise, at zero noise the gradient flow; the identification is at $\beta = \alpha/\Delta$.
> - $\alpha$ — the sample complexity: the number of training samples per squared input dimension, $n/d^2$.
> - $\Delta$ — the variance of the noise that each hidden unit of the teacher adds to its output.
> - $\kappa$ — the width ratio: the number of hidden units over the input dimension, $m/d$.

The identification is of the equilibrium of the stochastic dynamics at a stated temperature, under a time-translational-invariance and fluctuation–dissipation assumption that the source states as standard in dynamical mean-field theory and leaves unproved; it does not say what the zero-noise limit — gradient descent or gradient flow — reaches, which is what the conjecture above asks. The source's own zero-temperature analysis shows the stationary measure then concentrates on the global minimizers of the regularized loss and matches its long-time gradient-flow equations, and its long-time gradient-flow equations rest on a steady-state assumption of the same kind (Section 3.2, Claim 3); the conjecture remains open.

**Measurements on real datasets.** The hypothesis that training samples the posterior is not confined to this model. [[mingard2021sgd]] measure, for fully connected, convolutional and LSTM networks trained to zero training error on four classification datasets, the probability that the optimizer finds each function and compare it with the posterior probability of the same function, and find the two strongly correlated to first order on a log scale:

![[SGD finds functions in proportion to their Bayesian posterior]]

The measurement is of a correlation, on datasets whose posteriors are computed with the neural network Gaussian process approximation; it says nothing about parameters or training time, and it reports the effect of label noise only as a weakening of the agreement (Section 6); the concept page is [[SGD as a Bayesian sampler]].

**What training's noise does, exactly.** In the quadratic approximation, the stationary distribution of constant-step-size stochastic gradient descent is a Gaussian whose width the optimizer sets, and preconditioning the gradient by the inverse of its noise covariance makes it the Gaussian posterior exactly:

![[Preconditioned constant-step-size SGD samples the Gaussian posterior]]

The exactness holds within the approximation — a quadratic loss, Gaussian gradient noise, infinite training time, and a preconditioner tuned to the noise covariance — and the source of the measurement above names the mismatch outside it: the coarse-grained equation for SGD has anisotropic noise and does not converge exactly to the Bayesian posterior ([[mingard2021sgd]], Section 6, citing [[mandt2017stochastic]]).

This page reads the strands as being about one object — the distribution over functions or weights that training expresses — and none of the cited papers covers the conjecture's setting: the measurements are on real datasets with approximate posteriors, the exact statements are in a quadratic model with stochastic gradient descent, the Langevin result above is in the conjecture's model but at a positive temperature and for the equilibrium of a stochastic dynamics, and the conjecture is about full-batch gradient descent to convergence in a non-convex teacher-student model. No paper states this connection; it is this page's comparison of the strands.

## What a solution would have to show

A solution would have to say, for a teacher-student model in which the learner's features adapt, when the ensemble trained by gradient descent and the posterior average learn the same function, and what each learns when they do not. Concretely, three things are missing, each named by what the results above leave out.

First, a proof or a disproof of the conjecture in its own setting: that the distribution over the learned matrices of full-batch gradient descent, run to convergence from the prior, converges to the posterior of [[maillard2024bayes]] as the sizes grow — or a statement of where it does not. The source leaves the theoretical analysis of the properties it discovered numerically for future work (Section 6), and its only argument is a heuristic one about a spurious component that averaging is assumed to remove (Section 5.3).

Second, the noisy case. The source measures that under label noise the averaged ensemble keeps a gap to the minimum mean square error even with regularization, that above a threshold in the sample complexity every initialization converges to the same function, and that a relatively small $\ell_2$ penalty itself leads to the trivialization of the landscape, so that averaging does not improve the error (Section 5.3, Figure 4; Appendix F.3). This page reads the literature as not stating what the ensemble converges to there, nor what the posterior average converges to — the two being different objects once training no longer samples the posterior; no cited paper makes that statement.

Third, the bridge from the model to the measurements. [[SGD finds functions in proportion to their Bayesian posterior]] compares distributions over functions on real datasets with approximate posteriors; the conjecture compares a training rule with an estimator in one solvable model. This page suggests a statement that would connect the two — for instance, that the factor-of-two signature of a Gibbs-like run is measurable in the settings of the measurements, or that the agreement of the measurements implies something about the ensemble's limit; no cited paper proposes such a connection. None of the sources measures the distribution over the learned parameters itself, as opposed to the functions or the errors; [[maillard2024bayes]] writes the learned matrix of a single run and averages it over runs, but not its distribution, and the conjecture is about that distribution.

## Approaches tried

- **Comparison with the Bayes-optimal estimator in a solvable model** ([[maillard2024bayes]]). Compute the minimum mean square error of a quadratic-activation teacher in the limit of extensive width and quadratically many samples, by the replica method and by a reduction to matrix denoising whose free entropy it computes as a sketch of a mathematical proof, and compare it numerically with gradient descent run from the prior. It gave the closed form of [[Bayes-optimal error of a quadratic-activation teacher network]] — heuristic, resting on two unproved conjectures — the two measurements behind the conjecture, and the observation that the sample complexity above which the landscape trivializes falls as the noise grows, to a plateau at about $0.2$ for $\kappa = 1/2$, the noiseless threshold being the perfect recovery transition. It stopped at the conjecture: the source states that the rigorous establishment of the gradient-descent properties it discovered is left open, and that the theoretical analysis is left for future work (Section 6).
- **Measurement of the optimiser probability against the posterior** ([[mingard2021sgd]]). Train networks to zero training error many times, record the function each run returns, and compare the frequency of each function with its posterior probability under the neural network Gaussian process approximation. It gave the correlation of [[SGD finds functions in proportion to their Bayesian posterior]] and the observation that the posterior favours low-error functions. It stopped at the correlation: the functions are distinguished only by their labels on a small test set, the posterior is an approximation, and the source conjectures that the optimiser probability follows the same exponential behaviour as the posterior over the whole range of generalisation error (Section 4.1).
- **The stationary distribution of a stochastic process** ([[mandt2017stochastic]]). Replace constant-step-size SGD by an Ornstein–Uhlenbeck process and compute its stationary distribution: a Gaussian whose covariance is proportional to the learning rate and the noise covariance and inversely proportional to the Hessian. It gave [[Preconditioned constant-step-size SGD samples the Gaussian posterior]], exact within the quadratic approximation and with a preconditioner tuned to the noise. It stopped at the approximation: outside the quadratic model and the tuned preconditioner the stationary distribution is not the posterior, as the source of the measurement above itself notes.
- **Regularization and ensembling as approximations to the posterior** ([[cornacchia2022learning]], [[aubin2019committee]]). In the multi-class teacher-student perceptron, compare empirical risk minimization with the Bayes-optimal estimator: optimally regularized cross-entropy comes close to the optimal error, the square loss keeps a finite gap, and empirical risk minimization at fixed penalty decays more slowly than the Bayes-optimal error; in the committee machine, approximate message passing — conjectured optimal among polynomial algorithms — falls above the information-theoretic optimum in a hard phase. In the perceptron the optimally regularised cross-entropy loss comes close to the Bayes-optimal error while the square loss does not ([[cornacchia2022learning]], Section 4); in the committee machine the gap is between what AMP reaches and what is information-theoretically possible ([[aubin2019committee]], Section 4.2). This page reads both as not identifying what a trained ensemble converges to when the gap is open; neither paper makes that statement.
