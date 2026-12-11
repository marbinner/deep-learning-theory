---
type: paper
title: "Simple Statistical Gradient-Following Algorithms for Connectionist Reinforcement Learning"
authors: ["Ronald J. Williams"]
year: 1992
venue: "Machine Learning 8:229-256"
doi: 10.1007/BF00992696
aliases: ["Williams 1992"]
summary: Introduces REINFORCE, a class of policy-gradient algorithms that adjust the weights of a stochastic network along an estimate of the gradient of expected reinforcement, with theorems for immediate and for episodic reinforcement.
review: draft
---

## What it shows

- **REINFORCE algorithms.** A learning rule for a network of stochastic units in which each parameter is incremented by an amount

  $$\Delta w_{ij} = \alpha_{ij}(r - \beta_{ij})e_{ij},$$

  with $r$ the reinforcement, $\beta_{ij}$ a baseline that is conditionally independent of the unit's output given the weights and the input, $\alpha_{ij} \ge 0$ a rate factor that depends at most on the weights of unit $i$ and the trial number, and $e_{ij} = \partial \log g_i/\partial w_{ij}$ the characteristic eligibility of the weight (Section 4). Theorem 1 states that the inner product of the expected update and the gradient of the expected reinforcement is nonnegative, and that with one rate for all parameters the expected update is that rate times the gradient; Theorem 2 gives the same for the episodic form, in which the eligibilities of the steps of an episode are summed and multiplied by the reinforcement received at its end, with the baseline independent of every output of the episode and the rate factor depending at most on the weights of unit $i$ and the episode number (Section 5).
- **Special cases.** A network of Bernoulli-logistic units, each outputting $1$ with probability $q_i$, gives an update proportional to the reinforcement, the difference between the output and its probability, and the input (Eq. 8); this is the associative reward-inaction algorithm, which is the case of no penalty (`λ = 0`) of the associative reward-penalty algorithm, and subtracting an exponentially averaged estimate of past reinforcement, a reinforcement comparison, is also a REINFORCE algorithm (Eqs. 9 and 10). The rule is derived too for a Gaussian unit, whose mean and standard deviation are the parameters, and Proposition 1 gives the characteristic eligibility of the mean for distributions whose probability mass or density has the form `g(y, μ, θ_2, ..., θ_k) = exp[Q(μ, θ_2, ..., θ_k)y + D(μ, θ_2, ..., θ_k) + S(y)]`, which the paper calls special cases of exponential families (Section 6).
- **Compatibility with backpropagation.** The characteristic eligibility can be injected at each stochastic output unit and propagated backward through deterministic hidden units, and the same argument applies to backpropagating through a random number generator written as a differentiable function of its parameters (Section 7).
- **What the analysis does not give.** The paper states that it offers no prediction of the asymptotic behaviour of REINFORCE algorithms, no guarantee that they converge, and no basis for choosing the reinforcement baseline; it reports simulations in which they converge to local optima, are generally slow, and often need a carefully chosen reinforcement function (Sections 8.1 to 8.5).

> [!notation]
> - $r$ — the reinforcement: the scalar reward received after a trial.
> - $\beta$ — the reinforcement baseline that is subtracted from it; $\beta_{ij}$ is that of the weight $w_{ij}$.
> - $e$ — the characteristic eligibility of a weight: the derivative of the logarithm of the unit's output distribution with respect to it; $e_{ij}$ is that of $w_{ij}$.
> - $g$ — the distribution of a unit's output given its input and weights; $g_i$ is that of unit $i$.
> - $\alpha$ — the learning rate factor of the source; $\alpha_{ij}$ is that of the weight $w_{ij}$.
> - $q$ — the probability that a Bernoulli-logistic unit outputs $1$; $q_i$ is that of unit $i$.
> - $\Delta$ — the change of a quantity in one update: $\Delta w_{ij}$ is the change of the weight $w_{ij}$.

## Limits

- The results are about the direction of the expected update, not about convergence: the paper says that if such an algorithm converges, one might expect a local maximum, but that there need be no convergence, and that simulation is the primary source of understanding of their behaviour (Section 8.1).
- Some of the experiments reported are preliminary: the paper says that some have been reported in the literature and some are currently only preliminary (Section 8.1).
- The framework is that of associative immediate-reinforcement tasks and of episodic tasks with one reinforcement at the end of the episode; the paper says that delayed reinforcement is handled by combining such a learner with a critic, as in actor-critic methods and Q-learning (Section 1).
