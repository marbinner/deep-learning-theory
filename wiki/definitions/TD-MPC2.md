---
type: definition
kind: procedure
family: rl-algorithm
summary: "A model-based reinforcement learning algorithm that plans by trajectory optimization in the latent space of a learned implicit world model, trained by joint-embedding prediction, reward prediction and TD-learning."
axis: algorithm
source: "[[hansen2024tdmpc]]"
locator: "Section 3, Equations (2)–(6)"
variant-of:
built-from: "[[World models]]"
approach: model-based
on-policy:
value-function: yes
world-model: yes
trust-region: none
baseline: none
action-space: continuous
review: draft
---

**TD-MPC2** is a model-based reinforcement learning algorithm that chooses actions by local trajectory optimization in the latent space of a learned implicit (decoder-free) world model and trains that model by joint-embedding prediction, reward prediction and TD-learning. The world model is five components: an encoder $h$ maps the observation $s$ and the task embedding $e$ to a latent representation $z$, a latent dynamics model $g$ maps a latent state and an action to a next latent state, and three heads predict the reward, the terminal value and an action,

$$z = h(s, e), \qquad z' = g(z, a, e), \qquad \hat{r} = \psi(z, a, e), \qquad \hat{q} = Q(z, a, e), \qquad \hat{a} = \boldsymbol{\pi}(z, e).$$

The encoder, the dynamics model, the reward head and the terminal-value head are trained jointly by minimizing

$$\mathcal{L} = \mathbb{E}_{(s, a, r, s')_{0:J} \sim \mathcal{M}} \left[ \sum_{\tau=0}^{J} \rho^{\tau} \left( \lVert z'_{\tau} - \operatorname{sg}(h(s'_{\tau})) \rVert^2_2 + \operatorname{CE}(\hat{r}_{\tau}, r_{\tau}) + \operatorname{CE}(\hat{q}_{\tau}, q_{\tau}) \right) \right],$$

the TD-target being $q_{\tau} = r_{\tau} + \gamma \bar{Q}(z'_{\tau}, \boldsymbol{\pi}(z'_{\tau}))$, with $\bar{Q}$ an exponential moving average of $Q$; the policy prior $\boldsymbol{\pi}$ is a stochastic maximum-entropy policy trained to maximize

$$\mathcal{L}_{\boldsymbol{\pi}} = \mathbb{E}_{(s, a)_{0:J} \sim \mathcal{M}} \left[ \sum_{\tau=0}^{J} \rho^{\tau} \left( \alpha Q(z_{\tau}, \boldsymbol{\pi}(z_{\tau})) - \beta \operatorname{H}(\boldsymbol{\pi}(\cdot \mid z_{\tau})) \right) \right],$$

with the gradients taken with respect to the policy prior alone. At each decision step the agent chooses its action by Model Predictive Path Integral planning over action sequences of horizon $J$, evaluated by rolling out latent trajectories with the model and bootstrapped beyond the horizon by the terminal-value head,

$$\mu^{\star}, \sigma^{\star} = \arg\max_{\mu, \sigma} \mathbb{E}_{(a_t, \dots, a_{t+J}) \sim \mathcal{N}(\mu, \sigma^2)} \left[ \gamma^{J} Q(z_{t+J}, a_{t+J}) + \sum_{k=t}^{J-1} \gamma^{k} \psi(z_k, a_k) \right],$$

and plays $a_t \sim \mathcal{N}(\mu^{\star}_t, \sigma^{\star}_t)$, warm-starting the next decision step from the solution of the previous one. For multi-task learning, all five components are conditioned on a learnable task embedding whose $\ell_2$-norm is at most $1$, and multiple observation and action spaces are accommodated by zero-padding and action masking.

```quote
TD-MPC is a model-based reinforcement learning (RL) algorithm that performs local trajectory optimization in the latent space of a learned implicit (decoder-free) world model. In this work, we present TD-MPC2: a series of improvements upon the TD-MPC algorithm. [...] We further show that agent capabilities increase with model and data size, and successfully train a single $317$M parameter agent to perform $\mathbf{80}$ tasks across multiple task domains, embodiments, and action spaces.
```

> [!notation]
> - $s$ — a state of the environment: the observation that the encoder maps to a latent representation.
> - $a$ — an action; $a_t$ is the action at step $t$.
> - $r_{\tau}$ — the reward received at step $\tau$.
> - $\gamma$ — the discount factor of the return.
> - $e$ — the task embedding: the learnable, fixed-dimensional vector that every component is conditioned on in multi-task learning.
> - $z$ — the latent representation of a state: the output of the encoder $h$, and the state that the model rolls out in planning.
> - $h$ — the encoder of the world model: the function that maps an observation and the task embedding to their latent representation.
> - $g$ — the latent dynamics model: the function that maps a latent state and an action to the next latent state.
> - $\psi$ — the reward head: the function that predicts the reward of a transition from the latent state and the action.
> - $Q$ — the terminal-value head: the function that predicts the discounted sum of future rewards from the latent state and the action; $\bar{Q}$ is an exponential moving average of it, used in the TD-target.
> - $\boldsymbol{\pi}$ — the policy prior: the stochastic maximum-entropy policy that predicts the action which maximizes the terminal value and guides the planner. This note writes it bold, as [[MuZero]] does for its search policy, because the wiki reserves $\pi$ for the ratio of the circumference of a circle to its diameter and $p$ for the number of parameters.
> - $\rho$ — the temporal coefficient of the model and policy objectives: a constant in $(0, 1]$ that weighs temporally farther steps less.
> - $\alpha$, $\beta$ — the weights of the value and of the entropy in the policy objective.
> - $\operatorname{sg}$ — the stop-gradient operator: the gradient does not pass through it.
> - $\operatorname{CE}$ — the cross-entropy of its first argument as a distribution against the soft target in its second argument.
> - $\operatorname{H}$ — the entropy of its argument: the entropy of the policy prior at the latent state.
> - $\mathcal{M}$ — the replay buffer: the trajectories of past interaction that the model is updated from.
> - $J$ — the planning horizon: the number of actions that a plan covers, $3$ by default.
> - $\tau$ — the step of a training sequence: the index the two objectives sum over, from $0$ to $J$.
> - $q_{\tau}$ — the TD-target at step $\tau$: the reward plus the discounted terminal value of the next state.
> - $\hat{q}_{\tau}$ — the terminal value the head $Q$ predicts at step $\tau$.
> - $\mu$ — the mean of the Gaussian over action sequences that the planner optimizes; $\mu^{\star}$ is its value at the optimum.
> - $\mu^{\star}$, $\sigma^{\star}$ — the mean and the standard deviation of the Gaussian over action sequences that the planner optimizes; $\mu$, $\sigma$ are any pair of them, and $\mathcal{N}(\mu, \sigma^2)$ the Gaussian they define.

## Remarks

- The source writes the planning horizon `H`; this note writes $J$, because $H$ is the wiki's symbol for the Hessian. The source writes the temporal coefficient of the two objectives `\lambda`; this note writes $\rho$, because $\lambda$ is the wiki's symbol for the strength of a penalty. The source writes the entropy `\mathcal{H}`; this note writes $\operatorname{H}$, because $\mathcal{H}$ is the wiki's symbol for a Hilbert space. The source writes the replay buffer `\mathcal{B}`; this note writes $\mathcal{M}$, as [[Soft actor-critic]] does, because $\mathcal{B}$ is the wiki's symbol for the squared bias of a risk. The source writes the latent dynamics model `d` and the reward and terminal-value components `R` and `Q`; this note writes $g$ for the dynamics model, because $d$ is the wiki's symbol for the input dimension, and $\psi$ for the reward head, because $R$ is the wiki's symbol for the risk; the terminal-value component keeps $Q$, as in [[Twin delayed DDPG]]. The source writes the policy prior `p`; this note writes $\boldsymbol{\pi}$, because $p$ is the wiki's symbol for the number of parameters and $\pi$ the ratio of the circumference of a circle to its diameter, and marks it bold, as [[MuZero]] does for its search policy.
- The source numbers the steps of a training sequence from `0` to `H`, `H` being the planning horizon (`3` in every experiment, Table 8); the objectives above sum to `J`, the same horizon as the planner.
- `variant-of` is left empty: TD-MPC2 changes the TD-MPC algorithm (the source's Appendix A lists the changes), but this wiki has no entry for TD-MPC and no hub plans one, so there is no note for the property to link to.
- `on-policy` is left empty: the paper does not say whether TD-MPC2 is on-policy or off-policy. The model and the policy prior are fitted to sequences sampled from the replay buffer $\mathcal{M}$, while new data is collected by planning with the learned model (Section 3.1).
- `trust-region` is `none` and `baseline` is `none`: the paper states no trust region and no baseline in either objective; the policy objective (Equation 4) subtracts the entropy only, weighted by $\beta$, and no advantage or baseline is formed.
- `action-space` is `continuous`: the paper formulates an infinite-horizon MDP with continuous action spaces (Section 2) and leaves extending TD-MPC2 to discrete action spaces an open problem (Appendix I); every experiment is on continuous-control tasks.
- `built-from` names [[World models]], which the hub plans as an entry for an agent that learns a compressed model of its environment and a controller inside it: TD-MPC2 is such an agent, and its five components are trained jointly and used for planning in the model's latent space.
- The paper's improvements over TD-MPC, as Appendix A lists them: MLP components with LayerNorm and Mish activations instead of plain MLPs with ELU; the SimNorm simplicial normalization of the latent state; an ensemble of five terminal-value heads with $1\%$ dropout, their target being the minimum of two randomly subsampled moving averages; discrete regression (soft cross-entropy) of rewards and values in a $\log$-transformed space; a stochastic maximum-entropy policy prior instead of a deterministic Gaussian one; and a multi-task framework with learnable task embeddings and zero-padding with action masking, trained with uniform sampling from the replay buffer instead of prioritized sampling and without the momentum of MPPI.
- The default configuration trains a $5$M-parameter agent (5,389,930 parameters) with one set of hyperparameters across all $104$ tasks of DMControl, Meta-World, ManiSkill2 and MyoSuite: batch size $256$, update-to-data ratio $1$, replay buffer of $1{,}000{,}000$ transitions, planning horizon $3$ with $6$ planning iterations ($8$ when the action space has dimension at least $20$) and a population of $512$, $101$ bins for the reward and value distributions, and Adam with learning rate $3 \times 10^{-4}$ ($1 \times 10^{-4}$ for the encoder) (Section 4.1, Appendix H). The largest agent has $317$M parameters and performs $80$ tasks, trained on a dataset of $545$M transitions from the replay buffers of $240$ single-task agents (Section 4.1).