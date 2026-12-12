---
type: definition
kind: procedure
family: rl-algorithm
aliases: [QR-DQN]
summary: "An off-policy, value-based variant of DQN that represents the state-action return distribution by a fixed set of quantile locations and trains them by quantile regression against the distributional Bellman target."
axis: algorithm
source: "[[dabney2017distributional]]"
locator: "Section 'Quantile Regression dqn' and Algorithm 1"
variant-of: "[[Deep Q-network]]"
approach: value-based
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Quantile regression DQN** (QR-DQN) is a value-based, off-policy variant of the [[Deep Q-network]] that learns the distribution of the state-action return rather than only its mean, representing it by $N$ adjustable quantile locations with fixed uniform probabilities. For a state $s$ and an action $a$, the network with parameters $\theta$ outputs the locations $\zeta_1(s,a),\dots,\zeta_N(s,a)$ and defines the quantile distribution

$$Z_\theta(s,a) := \frac{1}{N}\sum_{i=1}^{N}\delta_{\zeta_i(s,a)},$$

whose $i$-th location estimates the quantile of the return at the level $\hat\tau_i = (2i-1)/(2N)$, the midpoint of the interval $[\tau_{i-1},\tau_i]$ with $\tau_i = i/N$ (equation 7 and Lemma 2 of the source). The locations are trained by quantile regression against the distributional Bellman target: with $s'$ the next state, $r$ the reward received, $\gamma$ the discount factor and $a^\star$ the greedy action at $s'$ with respect to the mean of the quantile distribution there, the target for the $j$-th location is

$$\hat\zeta_j := r + \gamma\,\zeta_j(s',a^\star), \qquad a^\star = \arg\max_{a'}\frac{1}{N}\sum_{j=1}^{N}\zeta_j(s',a'),$$

and the loss minimized at a transition is

$$\sum_{i=1}^{N}\mathbb{E}_{j}\Bigl[\rho^\kappa_{\hat\tau_i}\bigl(\hat\zeta_j - \zeta_i(s,a)\bigr)\Bigr],$$

where the indices $i$ and $j$ run over the $N$ locations of the online and the target distribution, $\mathbb{E}_j$ averages over the target locations, and $\rho^\kappa_\tau(u) = |\tau-\mathbf{1}\{u<0\}|\,h_\kappa(u)$ is the quantile Huber loss, with $h_\kappa$ the Huber loss of threshold $\kappa$ (equations 8 to 10 and Algorithm 1). QR-DQN keeps the architecture of DQN and changes three things: the output layer has size $|\mathcal{A}|\times N$, the Huber loss becomes the quantile Huber loss, and RMSProp becomes Adam (Section "Quantile Regression dqn"). Unlike c51 it needs no projection onto a fixed support and no hyper-parameter for the bounds of that support, and its only additional hyper-parameter is the number of quantiles $N$ (Section "Quantile Regression dqn").

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r$ — the reward received for a transition.
> - $\gamma$ — the discount factor of the return.
> - $\mathcal{A}$ — the action space: the finite set of legal actions.
> - $Z_\theta(s,a)$ — the quantile distribution of the return after taking $a$ in $s$, defined by the network with parameters $\theta$.
> - $N$ — the number of quantile locations: the number of adjustable values of the quantile distribution.
> - $\zeta_i(s,a)$ — the $i$-th quantile location: the estimated value of the quantile function of the return at the level $\hat\tau_i$.
> - $\tau_i$ — the cumulative probability of the $i$-th location, $\tau_i = i/N$, with $\tau_0 = 0$; $\hat\tau_i = (\tau_{i-1}+\tau_i)/2$ its midpoint.
> - $z$ — a real number: the point at which a Dirac measure sits.
> - $\delta_z$ — the Dirac measure at $z$: a unit mass at the point $z$ of the real line.
> - $\hat\zeta_j$ — the target of the $j$-th location: the reward plus the discounted $j$-th location at the greedy action of the next state.
> - $u$ — the argument of the quantile regression loss: the difference between a target location and an online location.
> - $\rho^\kappa_\tau$ — the quantile Huber loss at the level $\tau$ with threshold $\kappa$.
> - $h_\kappa$ — the Huber loss with threshold $\kappa$.
> - $\kappa$ — the threshold of the Huber loss, inside which it is quadratic.

```quote
For a concrete algorithm we will build on the dqn architecture [2015]. We focus on the minimal changes necessary to form a distributional version of dqn. Specifically, we require three modifications to dqn. First, we use a nearly identical neural network architecture as dqn, only changing the output layer to be of size $|\mathcal{A}|\times N$, where $N$ is a hyper-parameter giving the number of quantile targets. Second, we replace the Huber loss used by [...] with a quantile Huber loss (full loss given by Algorithm 1). Finally, we replace RMSProp [2012] with Adam [2015]. We call this new algorithm quantile regression dqn (qr-dqn).
```

## Remarks

- The source writes the state as `x`, the quantile locations as `\theta_i`, the Bellman target as `\mathcal{T}\theta_j`, and the network parameters implicitly; this note writes the state $s$, the locations $\zeta_i$, the target $\hat\zeta_j$, and keeps $\theta$ for the parameters of the network, because the wiki's $\theta$ is the vector of all trainable parameters. The source writes the learning rate as `\alpha` and the number of quantile targets as `N`; this note does not need the learning rate and keeps $N$ for the number of locations. The source's Algorithm 1 writes the greedy action at the next state with the current state's symbol `x`; this note writes $s'$, as the text of the section does.
- The quantile distribution of equation 7 replaces the fixed locations and adjustable probabilities of [[C51]] by adjustable locations with the fixed uniform probabilities $1/N$; the quantile regression loss of equation 8 is asymmetric, penalizing an overestimation by the level $\tau$ and an underestimation by $1-\tau$, and its expectation is minimized at the $\tau$-quantile (Section "Quantile Regression"). The quantile Huber loss of equation 10 reverts to the quantile regression loss for $\kappa = 0$, which the paper writes `\rho^0_\tau = \rho_\tau`.
- The paper states that the Bellman operator followed by the projection onto a quantile distribution is a contraction in the maximal form of the $\infty$-Wasserstein metric, for Markov decision processes with countable state and action spaces (Proposition 2, equation 11), and that the combined operator has a unique fixed point. It also gives the policy-evaluation update, quantile regression temporal difference learning, as equation 12; this entry is the control algorithm, QR-DQN.
- The catalogue properties come from what the source states. Q-learning, which the algorithm is built on, is "an off-policy reinforcement learning algorithm built around directly learning the optimal action-value function" (Section "Quantile Regression dqn"), so the approach is value-based and the algorithm is off-policy. It learns a state-action value distribution, whose mean is the value, so it learns a value function; it learns no model of the transitions or rewards, as Q-learning does not. The loss is a quantile regression loss with no constraint term, so there is no trust region, and no baseline is subtracted from the return. The action space of its experiments, the 57 Atari 2600 games, is discrete (Section "Evaluation on Atari 2600"), and the target takes a maximum over the actions at the next state (Section "Quantile Regression dqn" and Algorithm 1).
- The source's experiments compute the Bellman target with a target network, a periodic copy of the online network, as DQN does, and use `\alpha = 0.00005`, `\epsilon_{ADAM} = 0.01/32` and $N = 200$ after a sweep over five training games (Section "Evaluation on Atari 2600"). These are hyper-parameters of the experiments and not of the definition, which is written for any $N$ and any optimizer settings.
- The quantile regression loss and its Huber form have no entry of the catalogue; the wiki plans [[Huber loss]] as the loss family's entry for the plain Huber loss, not for the quantile variant. The entry's `variant-of` names [[Deep Q-network]], the algorithm it changes; its `built-from` is left empty because the quantile regression loss has no entry.
