---
type: foundation
summary: "The vocabulary of statistical mechanics that learning theory uses: the Gibbs measure, the partition function, free energy, order parameters, and the quenched and annealed averages."
home: "[[Foundations]]"
prerequisites: ["[[Bayesian inference]]"]
review: draft
---

> [!claim]
> A system of many configurations and the random data it sees is described by one function, its partition function; the logarithm of that function per degree of freedom is the free energy, whose non-analyticities are the phase transitions, and, where the free energy is self-averaging, the average that a typical sample follows is the quenched one.

**Statistical mechanics basics** is the vocabulary in which the statistical-physics side of learning theory is written. A system is a set of configurations — the parameters of a model, when the system is a network — and an energy that makes some configurations more likely than others. At a temperature the configurations are distributed as a [[Boltzmann-Gibbs measure]], and the constant that normalizes that measure is the [[partition function]]. The quantities that the framework computes are read off it: the [[free energy density]] is minus its logarithm per degree of freedom, divided by the inverse temperature, a phase transition is a non-analyticity of that free energy in the limit of large size, and the quantities that describe the state are the [[order parameter|order parameters]], averages over the measure. When the energy depends on random data, as it does when the configurations are the parameters of a network trained on a finite sample, there are two ways to average the free energy over that data, and the [[annealed free energy]] and the [[quenched free energy]] are what this wiki calls them. The objects are those of [[zdeborova2016statistical]], which states the dictionary, and of [[grant2023statistical]], which works it out for a network.

The dictionary between inference and physics is stated in one paragraph by [[zdeborova2016statistical]]: the posterior of an inference problem is a Boltzmann distribution, with the inverse temperature as an auxiliary parameter, the Hamiltonian the negative logarithm of the likelihood and the prior together, and the partition function as its normalizing constant (Section I.3.1). [[grant2023statistical]] applies it to a network: the parameters are the configurations, the prior over them is the reference measure, the training error times the number of examples is the energy, and the resulting Gibbs measure is the posterior over the weights (Sections I.3.3 and I.4).

## Definition

The vocabulary has four parts: the measure and its normalizing constant, the free energy, the two averages over the disorder, and the order parameters.

### The measure and the partition function

A system at a temperature puts a weight on each configuration that falls exponentially with its energy. The distribution that results is the Gibbs measure, the object that every statement on this subject is about ([[zdeborova2016statistical]], Section I.3.1).

![[Boltzmann-Gibbs measure]]

The constant that normalizes the measure is the partition function, and a thermodynamic quantity is a derivative of its logarithm. For the ensemble of networks of [[grant2023statistical]], it is an integral over the parameters of the prior times the exponential of minus the inverse temperature times the number of examples times the training error (Section I.3.2).

![[Partition function]]

### The free energy and the phases

The quantity that is kept is the logarithm of the partition function per degree of freedom, because that is the one that has a limit as the system grows. Its limit, and the non-analyticities that can appear in it only there, are the definitions of the free energy density and of a phase transition ([[zdeborova2016statistical]], Section I.3.4).

![[Free energy density]]

### The two averages

When the energy contains random data, the free energy is a random variable, and the free energy of the ensemble depends on which average is taken ([[zdeborova2016statistical]], Eq. (28)). The first is the average of the logarithm, which is the value of a typical sample.

![[Quenched free energy]]

The second averages the partition function itself, before the logarithm.

![[Annealed free energy]]

### The order parameters

A configuration of $p$ parameters cannot be described one parameter at a time, and it does not have to be: a few averages over the measure carry the state of the system.

![[Order parameter]]

## The smallest model: a Gaussian prior and a squared loss

The definitions become explicit in a linear model with a Gaussian prior, where every object of this page is a Gaussian integral.

Let the model be the linear predictor $\theta^\top x$ with $\theta\in\mathbb{R}^{p}$, let the loss be the squared error $\ell(\hat y, y)=\frac12(\hat y-y)^2$, and let the prior over the parameters be $\mathcal{N}(0,\sigma_0^2 I_p)$. On $n$ examples with inputs $x_i$ and labels $y_i$, the energy of the ensemble is

$$n\hat R(\theta)=\frac12\sum_{i=1}^{n}\left(y_i-\theta^\top x_i\right)^2=\frac12\lVert y-X\theta\rVert^2,$$

where $X$ is the matrix of the training inputs and $y$ the vector of their labels. The Gibbs measure is then the density proportional to

$$\exp\left(-\frac{1}{2\sigma_0^2}\lVert\theta\rVert^2-\frac{\beta}{2}\lVert y-X\theta\rVert^2\right),$$

which is Gaussian, with covariance and mean

$$\left(\frac{1}{\sigma_0^2}I_p+\beta X^\top X\right)^{-1},\qquad \beta\left(\frac{1}{\sigma_0^2}I_p+\beta X^\top X\right)^{-1}X^\top y .$$

The mean is the [[ridge estimator|ridge regression estimator]] with penalty $\lambda=1/(\beta\sigma_0^2)$: the colder the ensemble, the smaller the penalty, so that the zero-temperature limit is the least-squares fit. The partition function is the Gaussian integral of the same exponent,

$$Z_n(\beta)=\sigma_0^{-p}\det\left(\frac{1}{\sigma_0^2}I_p+\beta X^\top X\right)^{-1/2}\exp\left(-\frac{\beta}{2}\lVert y\rVert^2+\frac{\beta^{2}}{2}y^\top X\left(\frac{1}{\sigma_0^2}I_p+\beta X^\top X\right)^{-1}X^\top y\right),$$

and the free energy density is $-\log Z_n(\beta)/(\beta p)$. This is the model of the linear map that [[grant2023statistical]] works through, with the prior and the noise both Gaussian (Section I.5); the paper computes the average of the logarithm over the samples and reads the learning and generalization errors off it as derivatives.

> [!notation]
> - $\sigma_0$ — the standard deviation of the prior over the parameters.

## Facts used in this wiki

**The two averages are ordered.** The annealed average is computed more easily than the quenched one and never exceeds it, which is what makes it useful as a bound ([[zdeborova2016statistical]], Section II.5.1).

![[The annealed free energy is at most the quenched free energy]]

**At inverse temperature one, with the loss the negative log-likelihood, the partition function of a Bayes posterior is the evidence.** In general the evidence is the partition function divided by the normalization constant of the per-example likelihood, `z(\beta)`, raised to the number of examples ([[grant2023statistical]], Section I.4). The [[Bayesian free energy]] of a model and a prior is minus the logarithm of the partition function of its posterior, and its expansion in the sample size is [[The Bayesian free energy expands with the learning coefficient in place of half the parameter count]]. The quantities of this page are therefore the ones in which the singular-learning results of this wiki are stated.

**The free energy's non-analyticities are the phase transitions.** A transition is a non-analyticity of the free energy density in the limit, and not a rapid but smooth change ([[zdeborova2016statistical]], Section I.3.4). [[Phase transitions in learning]] is the page on the transitions that learning problems show, and it states them as thresholds of a sample complexity or a model size.

**The order parameters reduce the state to a few numbers.** In a network trained on teacher-generated data they are the overlaps of the student's weights with each other and with the teacher's ([[Order parameters of a teacher-student model]]); in a replica calculation they are the overlaps between replicas ([[Replica overlap]]). The framework of [[Statistical mechanics of learning]] is written in them: its closed equations are equations for these averages and not for the weights.

**The quenched average is what the replica method computes.** The average of a logarithm is not an average that can be taken term by term, and the [[replica method (definition)]] is the procedure that computes it by averaging a power of the partition function and continuing the exponent to zero ([[zdeborova2016statistical]], Section II.5.1).

## Where it stops working

**A transition needs the limit.** The free energy density of a finite system is a logarithm of a sum of exponentials and is analytic, so a genuine phase transition exists only in the limit; at finite size the same phenomenon is a rapid but smooth change, which the review distinguishes from a transition ([[zdeborova2016statistical]], Section I.3.4).

**Self-averaging is an assumption in general.** The quenched free energy is the free energy of a typical sample only where the free energy density is self-averaging. The review records that this has been proved in many cases (Section II.5.1) and that proving it in general is a non-trivial technical challenge, a place where the physics makes assumptions that are correct and enable progress but are not always easy to prove (Section I.3.4).

**The Gibbs ensemble is not an algorithm.** The measure is a distribution over configurations, and it arises without invoking a procedure that explores the configuration space ([[grant2023statistical]], Section I.3.3). Which configurations a training run visits, and how often, is a separate question; [[SGD favours wider minima over narrower ones at a higher noise scale]] is one statement about it, and the ensemble of this page is not that statement.

**The quenched average is hard, and the replica method is not a proof.** The review calls the computation of the quenched free energy a problem at the core of the statistical physics of disordered systems, and the analytic continuation of the replica method a risky step ([[zdeborova2016statistical]], Section II.5.1). [[Replica method]] is the page on the method and on where its results have been proved.

**The examples are synthetic.** The dictionary is stated for a known random model of the data, and the worked example above is Gaussian in the inputs, the prior and the noise. The review's setting is the teacher-student one, in which the teacher hands the student the data and some information about the distributions that generated them, and the Bayes-optimal case is the one in which that information is complete ([[zdeborova2016statistical]], Section I.2.2).

## Where it is used

- [[Statistical mechanics of learning]] is the framework whose order parameters, phase transitions and typical-case formulas are written in this vocabulary.
- [[Replica method]] and [[replica method (definition)]] compute the quenched free energy, and [[Replica overlap]] is the order parameter of that computation.
- [[Free entropy of a generalized linear model]] is a partition function per dimension and its limit, and [[Replica-symmetric free entropy of a generalized linear model]] is the replica-symmetric formula for it.
- [[Order parameters of a teacher-student model]] is the order parameter of a two-layer network, and the [[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension|dynamics of such a student]] is closed in it.
- [[Bayesian free energy]] is minus the logarithm of a partition function, and [[The Bayesian free energy expands with the learning coefficient in place of half the parameter count]] is its expansion.
- [[Langevin dynamics]] is a dynamics whose stationary distribution is a Gibbs measure, and [[Phase transitions in learning]] is the page on the thresholds that the free energy locates.