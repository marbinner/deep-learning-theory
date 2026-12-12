---
type: definition
kind: procedure
family: rl-algorithm
summary: "The third generation of Dreamer: a model-based agent that learns a world model, a critic and an actor concurrently from replayed experience, and masters over 150 tasks across diverse domains with a single fixed configuration."
axis: algorithm
source: "[[hafner2023mastering]]"
locator: "Learning algorithm, Equations (1)-(11)"
approach: model-based
value-function: yes
world-model: yes
trust-region: none
baseline: critic
action-space: [continuous, discrete]
review: draft
---

**DreamerV3** is a model-based reinforcement learning agent, the third generation of [[Dreamer]], that learns three neural networks concurrently from replayed experience: a world model, which encodes each observation $\omega_t$ into a stochastic representation $z_t \sim q_\xi(z_t \mid h_t, \omega_t)$ of a recurrent state $h_t = g_\xi(h_{t-1}, z_{t-1}, a_{t-1})$ and predicts from the model state $s_t = \{h_t, z_t\}$ a reward $r_t$, a continuation flag $c_t \in \{0,1\}$ and a reconstruction $\hat\omega_t$ of the input; a critic $v_\psi$ with parameters $\psi$ that predicts the distribution of the bootstrapped $\lambda$-return

$$G^\lambda_t = r_t + \gamma\, c_t\big((1-\kappa)\, v_t + \kappa\, G^\lambda_{t+1}\big), \qquad G^\lambda_T = v_T,$$

with $v_t = \mathbb{E}\, v_\psi(\cdot \mid s_t)$ the expectation of that distribution; and an actor $P_\theta(a_t \mid s_t)$ trained on trajectories imagined inside the world model by the REINFORCE estimator, with the returns normalized by $\max(1, D)$, where $D$ is an exponential moving average of the 5th-to-95th-percentile range of a batch of returns, and an entropy regularizer. The behaviour is learned purely from imagined trajectories of the world model, and the critic is also trained on transitions sampled from a uniform replay buffer. What is particular about it, as the source states, is that one configuration masters over 150 tasks across eight domains: robustness techniques of normalization, balancing and transformations — the symlog transformation for vector observations and the symexp twohot loss for the reward predictor and the critic, free bits on the two KL losses of the world model, a 1% uniform mixture for the categorical distributions of the encoder, the dynamics predictor and the actor, and percentile return normalization — keep the same hyperparameters stable across domains, and the components are updated by adaptive gradient clipping and the LaProp optimizer.

```quote
The algorithm consists of three neural networks: the world model predicts the outcomes of potential actions, the critic judges the value of each outcome, and the actor chooses actions to reach the most valuable outcomes. The components are trained concurrently from replayed experience while the agent interacts with the environment. [...] We use the Reinforce estimator 31 for both discrete and continuous actions, resulting in the surrogate loss function: [...] To improve value prediction in environments where rewards are challenging to predict, we apply the critic loss both to imagined trajectories with loss scale $\beta_{\mathrm{val}}=1$ and to trajectories sampled from the replay buffer with loss scale $\beta_{\mathrm{repval}}=0.3$.
```

> [!notation]
> - $\omega_t$ — the observation at step $t$: the image or the vector that the encoder maps into a representation.
> - $z_t$ — the stochastic representation at step $t$: a sample of a vector of softmax distributions, the encoder's output.
> - $h_t$ — the recurrent state at step $t$, updated by the sequence model of the world model.
> - $s_t = \{h_t, z_t\}$ — the model state: the concatenation of the recurrent state and the representation.
> - $q_\xi$ — the encoder of the world model: the distribution from which $z_t$ is drawn.
> - $g_\xi$ — the sequence model of the world model: the map that updates the recurrent state.
> - $\xi$ — the parameters of the world model.
> - $c_t$ — the continuation flag at step $t$: whether the episode continues.
> - $\gamma$ — the discount factor of the return.
> - $\kappa$ — the weight of the $\lambda$-return between the one-step estimate and the bootstrap.
> - $G^\lambda_t$ — the bootstrapped $\lambda$-return of the critic: its prediction target at step $t$.
> - $T$ — the length of a training sequence, whose steps the losses are summed over.
> - $v_\psi$ — the critic: the distribution $v_\psi(\cdot \mid s_t)$ it predicts over the returns from the model state $s_t$; $v_t = \mathbb{E}\, v_\psi(\cdot \mid s_t)$ is the expectation of that distribution, the readout the $\lambda$-return is built from.
> - $\psi$ — the parameters of the critic.
> - $P_\theta$ — the actor: $P_\theta(a \mid s)$ is the probability that the actor with parameters $\theta$ takes action $a$ at the model state $s$.
> - $D$ — the exponential moving average of the 5th-to-95th-percentile range of a batch of returns; the returns are divided by $\max(1, D)$.

## Remarks

- The source writes the sequence model as `f_φ`, the bootstrapped return as `R^λ_t` and the entropy weight as `η`; this note writes the sequence model $g_\xi$ and the return $G^\lambda_t$, because $f$ is the output of the model and $R$ is the risk in this wiki, and it renames the entropy weight $\eta$, which the wiki gives to the learning rate, in words as "the entropy regularizer". The source writes the observation as `x` and the world-model parameters as `φ`; this note writes the observation $\omega$ and the parameters $\xi$, because $x$ is the wiki's symbol for an input and $\varphi$ its symbol for an activation function.
- The source numbers the steps of a training sequence from `1` to `T` and sums the losses over them, and writes the imagination horizon as `H` with the value `15` (Table 4), while the batch length is `T` with the value `64`; this note keeps the same $T$ for the length of a training sequence and names the horizon of an imagined trajectory in words.
- The critic is regularized towards an exponential moving average of its own parameters, and the output weight matrices of the reward predictor and the critic are initialized to zeros, so that the agent does not hallucinate rewards at initialization ("Critic learning").
- The world model is learned from the replay buffer by a prediction loss, a dynamics loss and a representation loss with weights $1$, $1$ and $0.1$, the two KL losses clipped below one nat by free bits, and the categorical distributions of the encoder, the dynamics predictor and the actor are mixed with $1\%$ uniform ("World model learning"; appendix, "Distributions").
- DreamerV3 is evaluated on eight domains — Atari, ProcGen, DMLab, [[Atari 100k|Atari100k]], proprioceptive control, visual control, BSuite and Minecraft — with over 150 tasks, under one fixed configuration ("Benchmarks", "Minecraft").
- The paper does not say whether DreamerV3 is on-policy or off-policy, so this note leaves that property empty: the world model and the critic are learned from a replay buffer of past experience, while the actor is updated on imagined trajectories whose actions are sampled from the actor that is being updated ("Critic learning", Equation (6)).