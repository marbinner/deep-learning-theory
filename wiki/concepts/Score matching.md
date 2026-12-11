---
type: concept
summary: "Learning the gradient of the log-density of a distribution from its samples, without computing the normalizing constant."
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Diffusion models]]"]
explains: []
status: established
review: draft
---

> [!claim]
> Score matching estimates the gradient of the log-density of a distribution from samples of that distribution, without computing the normalizing constant of the model.

**Score matching** fits a probability density that is known only up to a normalizing constant by fitting its score: the gradient of the log-density with respect to the input ([[song2020sliced]]). The normalizing constant cancels from that gradient, and an integration by parts removes the data score from the objective, so the objective can be computed from samples without normalizing the model. A fitted score is enough to generate samples with [[Langevin dynamics]], and score-based generative models are built on this combination ([[song2019generative]]).

## Intuition

The score is a vector field on the input space: at each point it points in the direction in which the log-density grows fastest, and its length says how fast. Two densities that differ by a constant factor have the same score, because the logarithm of the factor is a constant and its gradient is zero, so the score carries no information about the normalizing constant ([[song2020sliced]], Section 2).

The natural objective is the expected squared distance between the model score and the score of the data. It cannot be computed as it stands, because the score of the data is an unknown function and estimating it non-parametrically would be a hard problem in its own right. The observation that makes score matching work is that integration by parts removes the data score from the objective: the distance becomes an expectation over the data of a quantity that depends on the model alone, namely the trace of the Jacobian of its score plus half the squared norm of its score ([[song2020sliced]], Section 2.1).

The two terms pull in opposite directions. The squared norm of the model score grows with the steepness of the model, and the trace of the Jacobian of the score is negative for a Gaussian, so minimizing it rewards concentration. In the Gaussian case the two terms balance at the sample second moment, as the next section shows.

## The smallest model that shows it

Take the model to be the zero-mean multivariate Gaussian with precision matrix $\Lambda$. Its score is $r_\Lambda(x) = -\Lambda x$, and the trace of the Jacobian of the score is $-\operatorname{tr}\Lambda$. The objective of [[The score matching objective is computable from the model alone]] is therefore the average over the sample of $-\operatorname{tr}\Lambda + \frac{1}{2}x_i^\top \Lambda^2 x_i$ ([[forbes2013linear]], Section 4).

Minimizing this over $\Lambda$ gives the inverse of the sample second-moment matrix. In one dimension, where $\Lambda = 1/\sigma^2$, the estimate is one over the sample mean square. It is exactly the maximum likelihood estimate, for every sample whose second-moment matrix is invertible and not only asymptotically, as the source proves ([[forbes2013linear]], Section 4.1). The result is the following.

![[Score matching of a zero-mean Gaussian model gives the maximum likelihood estimate]]

The example shows what the method is for. The normalizing constant of a Gaussian is known, so maximum likelihood is available, and score matching gives the same answer without using it. The two terms of the objective balance each other: the squared-score term grows with the precision and the trace term is $-\operatorname{tr}\Lambda$, so their sum is minimized at the sample second moment.

## Formal statement

Score matching is defined for a parametric family of densities $q_\theta$ on $\mathbb{R}^d$, known up to a normalizing constant $Z(\theta)$, and a data distribution $\mathcal{D}$ with density $\rho$ ([[song2020sliced]], Section 2). The object that is fitted is the score of the model.

![[Score function]]

The model need not be normalized, because the score does not depend on $Z(\theta)$ ([[song2020sliced]], Section 2). The objective is the expected squared distance between the two scores:

![[Score matching objective]]

That distance cannot be evaluated, because the score of the data is unknown. The first result replaces it by an expectation that depends on the model alone.

![[The score matching objective is computable from the model alone]]

Every term on the right is a function of the model evaluated at a data point, so its average over the sample estimates it without bias, and it can be minimized over the parameters. The estimator is defined as the minimizer of that sample objective.

![[Score matching estimator]]

The identity holds under [[Smooth data density with a finite score moment]] and [[Differentiable model score with a decaying boundary term]], but a minimizer is useful only if it recovers the true parameters. That needs the model to contain the data density, to identify the parameters, to be positive everywhere, and a parameter space that is compact with a score whose Jacobian and outer product are Lipschitz in the parameters.

![[Well-specified identifiable model with a positive density]]

![[Compact parameter space with Lipschitz model scores]]

Under those conditions and an exact minimization of the sample objective, the source asserts that the estimator converges to the truth as the sample grows:

![[The score matching estimator is consistent]]

Asymptotic normality adds second parameter derivatives that are Lipschitz near the true parameter.

![[Lipschitz second parameter derivatives of the model log-density]]

The source states it by the same argument as the sliced case, and says that there is no published proof of asymptotic normality for the standard estimator (Section 4.2, Remark 3; Appendix B.4, Corollary 1).

The objective has one practical obstacle: the trace of the Jacobian of the score is a sum of $d$ derivatives, one for each input coordinate ([[song2020sliced]], Section 2.1). Two variants avoid it. The first replaces the score of the data by the score of a noised copy, which a denoising objective learns.

![[Denoising score matching]]

The objective is a mean squared error between the clean data and a reconstruction from a noised copy, so the trace of the Jacobian never appears; at its minimizer the reconstruction is the conditional mean, and the score of the noised distribution is recovered from it. The source reports that the equivalent score matching objective on the perturbed data has the score of that distribution as its optimum ([[song2019generative]], Section 2.1). The second variant keeps the original distribution and replaces the trace by the product of the Jacobian of the score with a random projection vector:

![[Sliced score matching objective]]

![[The sliced score matching objective equals the projected Fisher divergence]]

The projected divergence is the expected squared distance between the two scores in one random direction, and the equality says that minimizing the sliced objective minimizes it up to the constant. The source reports that one projection takes two gradient operations, against $d+1$ for the trace ([[song2020sliced]], Section 3.1).

## Evidence and limits

The theory is exact for the objective: the identity of [[The score matching objective is computable from the model alone]] is an equality up to a constant that does not depend on the parameters. The consistency of [[The score matching estimator is consistent]] and the asymptotic normality of the estimator are asserted by the same argument as the sliced case rather than proved for the standard estimator; the paper says that there is no published proof of the asymptotic normality (Section 4.2, Remark 3). The evidence for the estimator in practice comes from the sources' examples. [[song2020sliced]] compares sliced score matching with score matching and with the scalable approximations on deep kernel exponential families, and with denoising score matching, approximate backpropagation and curvature propagation on normalizing flows; SSM-VR is comparable to score matching, SSM is more scalable, and score matching was too expensive to run on the NICE flow (Section 6.1). [[forbes2013linear]] applies the score matching estimator to Gaussian graphical models with symmetries, where its estimating equations are linear and the estimate can be computed without iteration; its experiments on the mathmarks dataset show the estimate approaching the maximum likelihood estimate as the sample grows (Sections 4 and 5.2).

The source calls the earlier result a "local consistency" because it established only that the objective is zero if and only if the parameter is the true one, not because an optimizer stops early (Section 4.1, Remark 1). The corollary assumes that the minimization returns the exact minimizer over the compact parameter space; an optimizer that stops at a local minimum is not covered. The sliced estimator has its own consistency and asymptotic normality theorems under the conditions on the projection vectors and a bounded moment (Sections 4.1 and 4.2).

The score of the data is undefined when the data lie on a low-dimensional manifold in a higher-dimensional input space, and score matching is then inconsistent. [[song2019generative]] states this as a consequence of the consistency theorem, and shows that perturbing the data with a small Gaussian noise fixes the support and makes the loss curve converge (Section 3.1). In regions of low data density there are too few samples to estimate the score accurately, and Langevin dynamics with the exact score recovers the relative weights of two separated modes incorrectly (Sections 3.2.1 and 3.2.2). The remedy in that paper is to estimate the score at several noise levels with one network and to sample by annealing the noise down, which it calls a noise conditional score network and annealed Langevin dynamics (Section 4).

The objective is about the score of the data it is given.

![[The optimal denoising score reproduces the training set]]

That result is about the minimizer of the objective, not about a network trained by gradient descent: the objective is typically highly non-convex in the parameters, and the source says that reaching the optimum needs sufficient capacity and may fail ([[gu2025memorization]]). Which score a trained network learns, and when it generates new samples instead of reproducing the training set, is the subject of [[Generalization and memorization in diffusion models]].

## Relation to other ideas

Score matching is an alternative to maximum likelihood for models whose normalizing constant is hard to compute. For the zero-mean Gaussian model the two estimators coincide exactly, as [[Score matching of a zero-mean Gaussian model gives the maximum likelihood estimate]] states, and [[forbes2013linear]] proves the same for every linear concentration model whose parameter space is closed under the Jordan product; for an exponential family the score matching estimating equations are linear in the parameters (Sections 3 and 4.1). The source does not claim that the two estimators coincide for other models.

The score is exactly what [[Langevin dynamics]] needs: with a step size that tends to zero and a number of steps that tends to infinity, the chain samples from the density whose score it follows, and with a finite step and a finite number of steps it is an approximation ([[song2019generative]], Section 2.2). Score-based generative modeling combines the two: it fits a score network by score matching and samples from it by Langevin dynamics, without adversarial training and without sampling during training ([[song2019generative]], Section 4.2).

The construction of [[song2019generative]] is one of the models that estimate the score at several noise levels: a single network conditioned on the noise level, trained by denoising score matching, and sampled by annealed Langevin dynamics. The page [[Diffusion models]] is about the family that generates by reversing a noising process, and the question of how accurately a score has to be estimated for the sampler to be accurate is the subject of [[Sampling guarantees for diffusion models]]. The question of which score a trained model actually learns is [[Why diffusion models generalize]].

A score network can also be the gradient of an energy-based model, in which case score matching trains the energy model without computing its partition function; the paper says its framework can be used in this way ([[song2019generative]], Section 6). The objective is a particular case of a divergence between the model and the data that depends on the score alone, the Fisher divergence ([[song2020sliced]], Section 2.1); the sliced version is the same divergence after a random projection (Section 3.1).