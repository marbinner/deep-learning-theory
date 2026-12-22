---
type: definition
kind: procedure
family: rl-algorithm
summary: "The likelihood-ratio policy gradient: it estimates the gradient of expected reinforcement from samples of the policy itself and updates the parameters along it, with no value function."
axis: algorithm
source: "[[Williams 1992]]"
locator: "Sections 4 and 5"
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: none
action-space: [discrete, continuous]
review: draft
---

**REINFORCE** is a policy-gradient algorithm: it estimates the gradient of the expected reinforcement with respect to the parameters of a stochastic network from the samples that the network itself draws, and moves the parameters along that estimate. With $\theta$ the parameters, $s$ an input to the network, $a$ an action drawn from the policy $\mathbb{P}_\theta(a \mid s)$, $r$ the reinforcement received after it, $\beta$ a baseline that does not depend on the action, and $\eta \ge 0$ a learning rate, one trial changes the parameters by

$$\Delta\theta = \eta \, (r - \beta) \, \nabla_\theta \log \mathbb{P}_\theta(a \mid s).$$

The source writes the rule for a network of stochastic units, each with a distribution $g_i$ over its output given its input and its weights, parameter by parameter: $\Delta w_{ij} = \eta_{ij}(r - \beta_{ij})e_{ij}$, where $e_{ij} = \partial \log g_i/\partial w_{ij}$ is the characteristic eligibility of the weight $w_{ij}$, the baseline $\beta_{ij}$ must be conditionally independent of the output of unit $i$ given the weights and the input, and the rate factor $\eta_{ij}$ must be nonnegative and depend at most on the weights of unit $i$ and the trial number. For an episode of $k$ steps that ends with one reinforcement, where the baseline $\beta_{ij}$ is independent of every output $a_i(t)$ of the episode and the rate factor $\eta_{ij}$ depends at most on the weights of unit $i$ and the episode number, the update sums the eligibilities of the episode, $\Delta w_{ij} = \eta_{ij}(r - \beta_{ij}) \sum_{t=1}^{k} e_{ij}(t)$. In the source's Bernoulli-logistic unit, which outputs $1$ with probability $q_i$ and $0$ otherwise, the rule becomes $\Delta w_{ij} = \eta (r - \beta)(a_i - q_i)s_j$, with $a_i$ the output of the unit and $s_j$ the $j$-th component of its input; the source derives the rule also for a Gaussian unit and for networks with deterministic hidden units, through which the characteristic eligibility is propagated backward.

> [!notation]
> - $s$ — an input to the network: the state in a reinforcement-learning task; $s_j$ is its $j$-th component.
> - $a$ — the action: the output that the network draws from its policy; $a_i$ is the output of unit $i$.
> - $r$ — the reinforcement: the scalar reward received after the action.
> - $\beta$ — the reinforcement baseline subtracted from the reward; it must not depend on the action that was taken, and $\beta_{ij}$ is that of the weight $w_{ij}$.
> - $g$ — the distribution of the output of a unit given its input and its weights; $g_i$ is that of unit $i$.
> - $e$ — the characteristic eligibility of a weight: the derivative of the logarithm of $g_i$ with respect to it; $e_{ij}$ is that of $w_{ij}$.
> - $q$ — the probability that a Bernoulli-logistic unit outputs $1$; $q_i$ is that of unit $i$.
> - $\Delta$ — the change of a quantity in one update: $\Delta\theta$ is the change of the parameters and $\Delta w_{ij}$ that of the weight $w_{ij}$.

```quote
Suppose that the learning algorithm for this network is such that at the end of each trial each parameter $w_{ij}$ in the network is incremented by an amount $\Delta w_{ij} = \alpha_{ij}(r - b_{ij})e_{ij}$, where $\alpha_{ij}$ is a learning rate factor, $b_{ij}$ is a reinforcement baseline, and $e_{ij} = \partial \ln g_i / \partial w_{ij}$ is called the characteristic eligibility of $w_{ij}$. Suppose further that the reinforcement baseline $b_{ij}$ is conditionally independent of $Y_i$, given $W$ and $x^i$, and the rate factor $\alpha_{ij}$ is nonnegative and depends at most on $w^i$ and $t$. (Typically, $\alpha_{ij}$ will be taken to be a constant.) Any learning algorithm having this particular form will be called a REINFORCE algorithm.
```

## Remarks

- The source writes the input to unit $i$ as `x^i`, its output as `Y_i`, the reinforcement as `r` and the baseline as `b_ij`; this note writes the state $s$, the action $a$, its components $s_j$ and the per-unit form with the source's indices. The rate factor of the source, `\alpha_{ij}`, is written $\eta_{ij}$ here, because $\eta$ is the learning rate of the wiki.
- The name is the acronym of "REward Increment = Nonnegative Factor × Offset Reinforcement × Characteristic Eligibility", which the source gives for the form of the rule (Section 4).
- The source proves that the expected update lies along the gradient of the expected reinforcement: the inner product of the two is nonnegative, and when the rate is the same for every parameter the expected update is that rate times the gradient (Theorem 1, and Theorem 2 for the episodic form). It gives no convergence guarantee, and says that a convergent run may end at a local maximum (Section 8.1).
- Reaching the best policy can take very long even without sampling noise. In a constructed example with one prompt, gradient ascent on the expected reward with exact gradients and a learning rate of at most $1/5$ first makes the best response exponentially rare, and then needs exponentially many steps to recover it, both in one over the square root of the accuracy asked for ([[Exact policy gradient can make the best response exponentially rare while the reward rises]]). The paper that proves this calls the exact version of the algorithm REINFORCE as well.
- The catalogue values are those of the algorithm the source defines, except that it fixes no particular baseline. It is a policy gradient, and it is on-policy: every update is computed from the action that the current policy draws and from the derivative of the logarithm of the probability that the current policy gave it. It learns no value function and no model of the environment; the source mentions a critic only as a separate component that handles delayed reinforcement (Section 1). It keeps no constraint on the size of a step. The baseline is a free choice: the defining rule subtracts $b_{ij}$, which must be conditionally independent of the output of unit $i$ given the weights and the input, and the source offers no basis for choosing among baselines (Sections 4 and 8.3). Its examples up to Eq. 8 use a zero baseline; it then gives reinforcement comparison, Eq. 9, which subtracts an adaptive estimate of upcoming reinforcement based on past experience, as a REINFORCE algorithm (Section 4). The catalogue's `baseline` property is therefore left out. The action space is both discrete and continuous: the source's units have Bernoulli outputs, and its Gaussian units have real-valued outputs, and it states that the results carry over to continuous-valued units when the distribution is a density (Section 2).
