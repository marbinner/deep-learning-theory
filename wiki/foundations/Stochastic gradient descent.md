---
type: foundation
summary: "Gradient descent with gradients estimated on minibatches."
aliases: [SGD]
home:
  - "[[Foundations]]"
  - "[[Optimization]]"
prerequisites: []
review: draft
---

> [!claim]
> Stochastic gradient descent moves the parameters a step against the average gradient of the loss on a batch of training examples. The batch makes each step noisy, and three facts about that noise are used across the wiki: the noise scale, the learning rate over the batch size, sets how large the batch may be before extra data stops shortening training; the number of weight updates, not the batch size, is what large-batch training loses; and in the large-width limit the trajectory of a two-layer network trained by one-pass SGD converges to a deterministic dynamics of the distribution of its neurons.

**Stochastic gradient descent** (SGD) is the iteration that trains the networks of this wiki: at every step the parameters move a little against the average gradient of the loss on a batch of training examples drawn anew, in place of the gradient on the whole training sample that [[Gradient descent]] uses. The batch is what makes deep learning cheap — a step costs a few examples instead of the whole sample — and what makes its theory hard: every step is a noisy estimate of the gradient, the noise shrinks with the batch size, and the trajectory it drives is not the trajectory of the full-batch iteration. The questions the rest of the wiki inherits from this page are how large the batch and the learning rate may be, what the noise does to the solution that training reaches, and what the iteration converges to when the network is wide. The definition is below; the facts this wiki uses are the noise scale and the batch-size schedules of the empirical papers, the number of updates as the quantity that large-batch training loses, and the mean-field limits of one-pass SGD on wide networks.

## Definition

SGD starts from parameters $\theta_0$ and iterates, with a learning rate $\eta_t$ and a batch of $B$ training examples drawn anew at every step,

$$\theta_t = \theta_{t-1} - \eta_t \, g_t, \qquad g_t = \frac{1}{B} \sum_{i} \nabla_\theta \, \ell\bigl(f(x_i; \theta_{t-1}), y_i\bigr),$$

so each step moves the parameters a distance $\eta_t$ times the average gradient of the loss on the batch. The batch is drawn from the data distribution $\mathcal{D}$, and whether the examples are drawn with or without replacement, whether they are revisited across steps, and whether momentum is added differ from one use to the next: a result that depends on any of them says which it means. With the whole training sample as the batch at every step the iteration is [[Gradient descent (definition)|gradient descent]], and the questions above become its questions with the noise removed.

![[Stochastic gradient descent (definition)]]

One epoch of reshuffling — drawing the whole training sample without replacement, in a random order — is a use of this iteration in which the examples are not drawn anew at every step. On a quadratic finite sum whose components lie between zero and the identity, the part of the one-epoch update operator that the pairings among the samples build is, after normalization by the norm of the one-step SGD operator, the expectation of a Gaussian-perturbed matrix exponential, and its norm is at most one for every step size; this is the contraction behind the advantage of reshuffling that [[liu2026why]] identify:

![[The pairing part of the expected update operator of random reshuffling is a Gaussian-perturbed matrix exponential and contracts]]

The one-epoch update operator of reshuffling then has norm at most that of the same number of steps of SGD with replacement, up to a step size of order one over the square root of the sample size, and that order is the best possible: a counterexample built from positive definite matrices fails beyond it, settling the optimal step-size scale of the RS–GD inequality in the COLT 2021 open problem of Yun, Sra and Jadbabaie:

![[Random reshuffling has the smaller expected update operator on a quadratic up to a step size of order one over the square root of the sample size]]

![[The supremum of the step sizes for which reshuffling beats SGD on a quadratic is of order one over the square root of the sample size]]

## Facts used in this wiki

**The noise scale sets the useful batch size.** A gradient estimated on a batch of size $B$ is a noisy estimate of the true gradient, and the scale of that noise relative to the gradient is what decides how much a larger batch buys.

> [!notation]
> - $G$ — the true gradient of the loss at the current parameters; $|G|$ is its Euclidean norm.

[[mccandlish2018empirical]] derive the gradient noise scale $\mathcal{B}_{\mathrm{noise}}=\operatorname{tr}(H\Sigma)/(G^{\top}HG)$, with $H$ the Hessian of the loss and $\Sigma$ the covariance of the per-example gradient over the data distribution (the source writes this covariance with the symbol the wiki reserves for the covariance of the inputs): it is the batch size at which the progress of one optimal step halves, below which increasing the batch size speeds training up almost linearly and above which it spends compute without shortening training. The critical batch size — the batch size beyond which adding data stops buying progress — sits at this scale, and the simplified noise scale $\operatorname{tr}(\Sigma)/|G|^{2}$, which drops the Hessian, predicts it to the order of magnitude across the tasks the paper measures, from MNIST to Dota 5v5. Both scales typically grow over the course of a training run, so the critical batch size depends on how far training has gone. The same scale reads the learning-rate schedule: [[smith2018decay]] show that the noise of the SGD trajectory scales like the learning rate over the batch size, $g\approx\varepsilon n/B$ in the wiki's symbols, so increasing the batch size at constant learning rate reproduces the learning curves of a decaying learning rate with fewer parameter updates, on CIFAR-10 and ImageNet. The page [[Batch size and learning rate scaling]] collects this scaling rule and the measurements behind it.

**Large-batch training loses updates, not data efficiency.** Training with a large batch reaches the same training loss in far fewer epochs, but at a constant learning rate it ends at worse test accuracy: the generalization gap. [[hoffer2017train]] attribute the gap to the small number of weight updates rather than to the batch size: stretching the large-batch regime so that it takes as many updates as the small-batch regime eliminates the gap on MNIST, CIFAR-10, CIFAR-100 and ImageNet, and keeping the covariance of the update step fixed as the batch grows means scaling the learning rate with the square root of the batch size. The random-walk model behind the account has the weights diffuse away from their initialization as the updates accumulate, which is why the number of updates, and not the number of examples seen, is the quantity to match. The gap and its remedies are collected on [[Implicit regularization of SGD]] and on the page [[Batch size and learning rate scaling]].

**In the large-width limit, one-pass SGD has a deterministic limit.** When each training example is visited at most once — the [[One-pass SGD]] assumption, under which the examples form a source of fresh noise at every step — the empirical distribution of the neurons of a wide two-layer network converges to a deterministic dynamics as the width grows. [[mei2018mean]] prove this and its consequences:

![[SGD converges to the distributional dynamics of a two-layer network]]

On two isotropic Gaussians the trained network then reaches near-optimal risk with a width proportional to the dimension and a number of samples linear in the dimension and independent of the width:

![[SGD trains a two-layer network to classify isotropic Gaussians]]

With added noise and weight decay the limit is a diffusion whose fixed point is the unique minimizer of a free energy, and the trained network's risk is within a constant times the parameter dimension over the inverse temperature of that minimizer:

![[Noisy SGD converges to the regularized risk minimizer in the mean-field limit]]

For a multilayer network whose hidden widths grow together, the SGD trajectory stays close to a mean-field trajectory that solves a system of ODEs, with a bound in the smallest width and the step size ([[nguyen2023rigorous]], Theorem 15):

![[The mean-field limit tracks a multilayer network trained by SGD]]

These are the statements that make the noise of SGD tractable: the limit is deterministic, and the noise enters only through the diffusion of the noisy case. The continuous-time versions of the iteration and the physics pictures built on them are on [[Stochastic differential equation approximations of SGD]] and [[Dynamical mean-field theory]].

## Where it is used

- [[Gradient descent]] is the noiseless case, the same iteration with the whole training sample as the batch; the stability threshold and the convergence facts there are what the stochastic statements above add noise to.
- [[SGD noise]] is the structure of the minibatch gradient noise — its scale, its covariance and its dependence on the loss — that the noise scale above measures.
- [[Batch size and learning rate scaling]] is the ratio of learning rate to batch size that sets the noise scale, and the schedules that follow from it.
- [[Momentum]] and [[Learning rate schedules and warmup]] are the two modifications of the iteration that the schedules above trade against each other.
- [[Implicit regularization of SGD]] is how the gradient noise biases training towards flatter solutions, the phenomenon the generalization gap above measures.
- [[Stochastic differential equation approximations of SGD]] and [[Dynamical mean-field theory]] are the continuous-time and large-width models of the iteration, of which the mean-field limits above are the rigorous versions for wide networks.
- [[Edge of stability]] is the regime of full-batch training past the stability threshold; the sharpness that rises there is read off the Hessian that enters the noise scale.
- [[Online learning dynamics in teacher-student models]] tracks one-pass SGD in teacher-student settings, where the assumption above holds by construction.
- [[Heavy-tailed gradient noise]] and [[SGD as a Bayesian sampler]] are two further accounts of what the noise of SGD does to training, each with its evidence.
- [[Convex optimization basics]] states the smoothness and strong convexity conditions on which convergence statements for the iteration rest.
