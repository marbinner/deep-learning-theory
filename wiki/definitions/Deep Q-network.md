---
type: definition
kind: procedure
family: rl-algorithm
aliases: [DQN]
summary: "An off-policy, value-based algorithm that trains a deep convolutional network to estimate action values from pixels, on minibatches of transitions drawn from a replay memory."
axis: algorithm
source: "[[mnih2013playing]]"
locator: "Section 2, Section 4 and Section 4.1, Algorithm 1"
variant-of: "[[Q-learning]]"
approach: value-based
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Deep Q-network** (DQN) is a value-based, off-policy variant of [[Q-learning]] that estimates the optimal action-value function $Q^\star(s,a)$ of a finite Markov decision process with a deep convolutional network $Q(s,a;\theta)$ and trains it by stochastic gradient descent. The network takes a fixed-length stack of preprocessed frames as input and has one output unit for each legal action, so that the values of all actions in a state come from one forward pass. At step $t$ the network is fitted to the squared temporal-difference error

$$\mathcal{L}(\theta_t)=\mathbb{E}_{s,a\sim\rho}\Bigl[\Bigl(\mathbb{E}_{s'\sim\mathcal{E}}\bigl[r+\gamma\max_{a'}Q(s',a';\theta_{t-1})\mid s,a\bigr]-Q(s,a;\theta_t)\Bigr)^{2}\Bigr],$$

where $\rho$ is the behaviour distribution over state-action pairs, $\mathcal{E}$ is the environment, $r$ is the reward of the transition, $\gamma$ is the discount factor, and the parameters $\theta_{t-1}$ of the previous iteration are held fixed while the loss of step $t$ is optimized (equation 2 of the source). Algorithm 1 estimates the expectation on minibatches of transitions drawn uniformly from a replay memory $\mathcal{M}$ of the last $N$ transitions, and writes the target with the current $\theta$ (see the remarks). The agent acts by an $\varepsilon$-greedy policy that takes a uniformly random action with probability $\varepsilon$ and the action maximizing $Q(s,a;\theta)$ otherwise.

> [!notation]
> - $s$ — a state of the environment: the fixed-length stack of preprocessed frames that the network reads.
> - $a$ — an action, one of the finite set of legal actions.
> - $r$ — the reward received after taking $a$ in $s$.
> - $\mathcal{E}$ — the environment: the emulator that returns the next state and the reward.
> - $\rho$ — the behaviour distribution: the distribution over state-action pairs from which the updates are drawn.
> - $\gamma$ — the discount factor of the return.
> - $Q$ — the action-value estimate of the network: the expected discounted return from a state and an action.
> - $Q^\star$ — the optimal action-value function: the largest expected discounted return achievable from a state and an action.
> - $\mathcal{M}$ — the replay memory: the most recent transitions, stored.
> - $N$ — the capacity of the replay memory, in transitions.
> - $\varepsilon$ — the probability of a random action in the behaviour policy.

```quote
We refer to a neural network function approximator with weights $\theta$ as a Q-network. A Q-network can be trained by minimising a sequence of loss functions $L_{i}(\theta_{i})$ that changes at each iteration $i$, [...] where $y_{i}=\mathbb{E}_{s^{\prime}\sim\mathcal{E}}\left[r+\gamma\max_{a^{\prime}}Q(s^{\prime},a^{\prime};\theta_{i-1})|s,a\right]$ is the target for iteration $i$ and $\rho(s,a)$ is a probability distribution over sequences $s$ and actions $a$ that we refer to as the behaviour distribution. The parameters from the previous iteration $\theta_{i-1}$ are held fixed when optimising the loss function $L_{i}\left(\theta_{i}\right)$. [...] We refer to convolutional networks trained with our approach as Deep Q-Networks (DQN).
```

## Remarks

- The source writes the parameters of iteration `i` as `θ_i` and those of the previous iteration as `θ_{i-1}`; this note writes them $\theta_t$ and $\theta_{t-1}$, and writes the replay memory as $\mathcal{M}$ where the source writes `D`.
- The loss of Section 2 computes its target with the parameters of the previous iteration, $\theta_{i-1}$, held fixed when the loss $L_i(\theta_i)$ is optimised (equation 2). Algorithm 1 writes the target with the current $\theta$: the target of a non-terminal transition is its reward plus $\gamma$ times the largest action value of the next state, read from the same network and the same parameters, and the step is taken on the squared difference between that target and the value of the transition. Either way the algorithm has no second network: the one Q-network generates the values and the targets.
- The architecture of the experiments is an $84 \times 84 \times 4$ input produced by a preprocessing map from the last four frames, two convolutional layers of 16 filters of $8 \times 8$ with stride 4 and 32 filters of $4 \times 4$ with stride 2, each followed by a rectifier, a fully connected layer of 256 rectified units and a linear output layer, one output per valid action; the number of valid actions was between 4 and 18 (Section 4.1).
- The training details of the experiments are RMSProp with minibatches of 32, a behaviour policy $\varepsilon$-greedy with $\varepsilon$ annealed linearly from 1 to 0.1 over the first million frames and fixed at 0.1 thereafter, 10 million frames of play, a replay memory of the one million most recent frames, rewards clipped to $+1$ and $-1$ during training, and actions selected on every fourth frame except in Space Invaders, where every third frame was used (Section 5).
- `world-model: false` and `on-policy: false` are what the paper states of the algorithm: it is model-free and it learns about the greedy policy while following a behaviour distribution (Section 2). `trust-region: none` and `baseline: none` record that the algorithm has neither: Algorithm 1 constrains no update to stay close to the previous policy and subtracts no baseline, because it updates action values rather than a policy gradient.