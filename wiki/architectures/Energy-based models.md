---
type: architecture
summary: "A density defined up to its normalizing constant by a network, and the training methods that avoid computing the constant."
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> An energy-based model defines a probability density as the exponential of minus an energy computed by a network, divided by a normalizing constant that is generally intractable. Its maximum-likelihood gradient is the difference between the data and model expectations of the energy gradient ([[nijkamp2020anatomy]], Section 2.1), and score matching fits the model's score without computing that constant, with consistency under stated conditions ([[Score matching]]).

The **energy-based model** is the architecture of generative models that define a probability density through a scalar energy function computed by a network. Unlike a normalized generative model such as a [[Variational autoencoder (definition)|variational autoencoder]] or a [[Normalizing flow]], an energy-based model specifies the density only up to its normalizing constant, or partition function, and the value of that constant is generally not available in closed form. Maximum likelihood for an energy-based model gives a difference of two expectations, one over the data and one over the model, and score matching fits the model without the normalizing constant. The survey of [[Restricted Boltzmann machine|restricted Boltzmann machines]] is one classical instance of the architecture; the deep convolutional potentials of [[nijkamp2020anatomy]] are another. This page collects what is known about the architecture itself: what it is, what its structure assumes, and the theory specific to it.

## Definition

An energy-based model is specified by an input space, a parametric energy potential, and the Gibbs–Boltzmann normalization:

![[Energy-based model (definition)]]

> [!notation]
> - $q_\theta(x)$ — the density of the energy-based model with parameters $\theta$.
> - $Z(\theta)$ — the normalizing constant, or partition function, of the model at parameters $\theta$.

The energy potential is computed by a network, for example the convolutional network with one output channel used by [[nijkamp2020anatomy]] (Section 2.1). The model density is proportional to $\exp(-U_\theta(x))$; the partition function $Z(\theta)$ is the integral of that unnormalized density over the input space, and computing it is generally intractable.

The smallest illustration is an input space with two states, $\mathcal{X} = \{0,1\}$, and energy $U_\theta(0) = 0$, $U_\theta(1) = -\theta$. The partition function is then the scalar $Z(\theta) = 1 + \exp(\theta)$, the density puts probability $\exp(\theta)/(1+\exp(\theta))$ on state $1$, and the log-odds of state $1$ over state $0$ is $\theta = U_\theta(0) - U_\theta(1)$, the negative of the energy difference $U_\theta(1) - U_\theta(0)$. In two states the normalizer is trivial; in a high-dimensional image space the integral has as many dimensions as the input and cannot be evaluated by enumeration. A [[Restricted Boltzmann machine (definition)|restricted Boltzmann machine]] is an energy-based model on binary visible and hidden units whose energy is linear in the visible–hidden products and whose visible marginal sums over exponentially many hidden states ([[Restricted Boltzmann machine]]).

## What its structure assumes

**The energy is a scalar function on the input space.** The architecture assumes an energy potential $U_\theta : \mathcal{X} \to \mathbb{R}$ from a parametric family, with parameters $\theta$, and the density is defined only where the integral $Z(\theta)$ is finite. The network's output is a scalar for each input, not a probability; the exponential and the normalizing constant turn it into a density. This is why the architecture can represent a density without a normalized parametrization.

**The objective is expected log-likelihood.** In the maximum-likelihood setting, the training objective is the expected negative log-likelihood of the data under the model, equivalently the Kullback–Leibler divergence from the data distribution to the model up to a constant:

![[Maximum-likelihood objective of an energy-based model]]

The objective assumes a data distribution $\mathcal{D}$ on the same input space and a model density that is positive where the data have support. It has no labels: the target is the data distribution itself. The objective also shows why the partition function matters: it enters as $\log Z(\theta)$, and its derivative is the model expectation that the gradient identity below requires.

**Differentiating the objective requires regularity.** The gradient identity below is obtained by differentiating under the integral that defines $Z(\theta)$. The source writes the identities without listing the conditions.

**The model expectation is the hard part.** The objective and its gradient depend on the model distribution $q_\theta$, not only on pointwise values of the energy. Exact evaluation of $\mathbb{E}_{x\sim q_\theta}[\cdot]$ requires integrating against the same intractable density. The standard training algorithms therefore replace this expectation by sampling: [[Langevin dynamics]] follows the gradient of the energy with added Gaussian noise and has the model density as its stationary distribution when the step size is small enough ([[nijkamp2020anatomy]], Section 2.2, Eq. (9)); a finite number of steps gives an approximation whose error is an algorithmic choice, not part of the architecture. An alternative estimator below avoids the partition function by fitting only the model's score.

## Theory specific to it

**The maximum-likelihood gradient is a difference of data and model expectations.** Differentiating the objective gives a tractable data term and an intractable model term:

![[The maximum-likelihood gradient of an energy-based model is a difference of data and model expectations]]

The first expectation is estimated by a batch of training examples, called positive samples in the source. The second is over the current model and must be approximated or avoided. [[nijkamp2020anatomy]] approximate it by an average over negative samples obtained from a finite number of steps of MCMC from the current model (Section 2.1, Eq. (8)). At the exact optimum, the two expectations balance; the finite-step approximation need not.

**MCMC-based maximum likelihood can learn short-run samples without a valid steady state.** [[nijkamp2020anatomy]] train convolutional energy potentials by this procedure on two-dimensional toy distributions and on image data (MNIST, Oxford Flowers 102, CelebA and CIFAR-10), varying the number of Langevin steps, the noise and the initialization (Sections 3 and 4). They report two empirical findings. First, with non-convergent short-run Langevin dynamics, the model can produce realistic short-run image samples, including samples started from noise, while long-run samples have much lower energy and unrealistic appearance; the learned potential then is not an approximate data density because its steady state concentrates on images far from the data (Sections 3.2 and 4.1–4.2). Second, with noise included and its step size tuned to the data scale (about $0.015$ for $32 \times 32$ images with pixels in $[-1,1]$), persistent initialization and $500$ Langevin steps can train potentials whose long-run steady-state samples are realistic images (Sections 3.3 and 4.3). These are qualitative observations on the models and datasets the paper tries, not a theorem about convergence, mixing or the ML objective; the paper gives no quantitative likelihood values for these models.

**Score matching fits the score, which does not involve the partition function.** The [[Score function|score]] of the model, the gradient of $\log q_\theta$ with respect to the input, contains no $Z(\theta)$: the constant disappears under differentiation. Score matching minimizes the expected squared distance between the model score and the data score, and integration by parts turns that distance into an expectation of a function of the model alone:

![[The score matching objective is computable from the model alone]]

Because the right-hand side can be averaged over the training sample, the estimator is the minimizer of the resulting sample objective. Under smoothness and decaying boundary terms, well-specifiedness and identifiability, positivity of the model density, a compact parameter space with Lipschitz score derivatives, exact minimization of the sample objective, and as the sample size tends to infinity, the estimator is consistent:

![[The score matching estimator is consistent]]

The source of the consistency result states it in a corollary without giving a complete proof for the standard estimator ([[Score matching]]). The direct objective needs the trace of the Jacobian of the model score, a sum of $d$ derivatives; the concept page describes sliced and denoising variants that avoid the trace, and the latter connects the architecture to [[Diffusion models]] ([[Score matching]]).

**What the theory leaves out.** The gradient identity is exact for the population objective; it says nothing about the bias of a finite-step sampler or the effect of a finite sample. Score matching's consistency result is stated for a well-specified compact model and an exact minimizer, and the source of the standard consistency corollary does not provide its full proof.

## Open questions

- **How accurate is finite-step MCMC training?** The maximum-likelihood gradient requires the expectation under the current model, and [[nijkamp2020anatomy]] obtain negative samples after a finite number of Langevin steps (Section 2.1). The paper shows empirically that short-run and long-run behavior can differ drastically (Sections 3.2 and 4.1–4.2), but gives no bound on the bias of the finite-step gradient or on the mixing time of the sampler; what conditions on the energy, step size and number of steps actually ensure a realistic steady state is open.
- **Can the partition function be estimated accurately in high dimensions?** [[nijkamp2020anatomy]] never use the partition function explicitly and evaluate models by samples rather than likelihood (Section 2.1), while score matching avoids the partition function by fitting only the score. The papers cited here do not give an absolute log-likelihood with a finite-sample guarantee for the image models considered.
- **Why do non-convergent models concentrate on unrealistic low-energy samples?** In the toy experiments of [[nijkamp2020anatomy]], non-convergent training produces densities that are sharply concentrated and different from the ground truth (Section 4.1), and in images the same behavior appears as oversaturated long-run samples (Sections 1.1 and 3.2). The paper describes the phenomenon and a tuning remedy, but offers no general characterization of when a learned energy has a benign steady state.
