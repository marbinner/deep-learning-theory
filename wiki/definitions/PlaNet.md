---
type: definition
kind: procedure
family: rl-algorithm
summary: "A model-based agent that learns a recurrent state-space model of the environment from images and chooses actions by cross-entropy planning in its latent space."
axis: algorithm
source: "[[hafner2019learning]]"
locator: "Sections 1--3"
approach: model-based
on-policy:
value-function: no
world-model: yes
trust-region:
baseline:
action-space: continuous
review: draft
---

**PlaNet**, the Deep Planning Network, is a purely model-based reinforcement learning agent that learns a latent dynamics model from image observations and chooses actions by online planning in the latent space of that model, without a policy or value network. The model is a recurrent state-space model: a recurrent network $g$ computes a deterministic state from the previous deterministic and stochastic states and the previous action, a stochastic state is drawn from the learned transition model conditioned on the deterministic state, and observation and reward models generate the image and the scalar reward from both parts of the state,

$$h_\tau = g(h_{\tau-1}, s_{\tau-1}, a_{\tau-1}), \qquad s_\tau \sim q(s_\tau \mid h_\tau), \qquad c_\tau \sim q(c_\tau \mid h_\tau, s_\tau), \qquad r_\tau \sim q(r_\tau \mid h_\tau, s_\tau).$$

An encoder infers an approximate belief over the current state from the history. At each step the agent plans with the cross-entropy method (CEM): it keeps a Gaussian belief over action sequences of horizon $J$, samples candidate sequences, evaluates each by the sum of the mean rewards predicted under the model along a sampled latent trajectory, and re-fits the belief to the best candidates. It plays the first action of the mean sequence and replans after the next observation, so that planning is model-predictive control in latent space. The model is trained on chunks of past episodes by a variational bound on the data log-likelihood, with the deterministic and stochastic paths; the paper also introduces latent overshooting, a variational objective that trains multi-step predictions in latent space.

> [!notation]
> - $\tau$ — the time step of an episode of interaction with the environment.
> - $c_\tau$ — the image observation at step $\tau$.
> - $a_\tau$ — the continuous action at step $\tau$; $a_{\tau:\tau+J-1}$ is a sequence of $J$ actions from step $\tau$.
> - $r_\tau$ — the scalar reward at step $\tau$.
> - $h_\tau$ — the deterministic part of the model state at step $\tau$: the output of the recurrent network.
> - $s_\tau$ — the stochastic part of the model state at step $\tau$.
> - $g$ — the recurrent network that computes the deterministic state.
> - $q$ — a distribution of the learned model: its transition, observation and reward models, which approximate the environment.
> - $J$ — the planning horizon: the number of actions that a plan covers.

```quote
In this paper, we propose the Deep Planning Network (PlaNet), a model-based agent that learns the environment dynamics from pixels and chooses actions through online planning in a compact latent space. To learn the dynamics, we use a transition model with both stochastic and deterministic components. Moreover, we experiment with a novel generalized variational objective that encourages multi-step predictions. PlaNet solves continuous control tasks from pixels that are more difficult than those previously solved by planning with learned models.
```

## Remarks

- The source writes the planning horizon `H`; this note writes $J$, because $H$ is the wiki's symbol for the Hessian. The source writes the distributions of the learned model with `p`; this note writes $q$, because $p$ is the wiki's symbol for the number of parameters.
- The source writes the time step `t`; this note writes $\tau$, because $t$ is the wiki's symbol for training time. The source writes the image observation `o`; this note writes $c$, because $o$ is the wiki's symbol for orders of growth.
- The source collects data by planning with the partially trained model and adds one episode every fixed number of update steps, written `C` in the source, to a growing dataset that starts from random seed episodes (Section 2 and Algorithm 1). It does not say whether the algorithm is on-policy or off-policy, so this note leaves that property empty.
- The experiments are six continuous-control tasks of the DeepMind Control Suite observed as $64 \times 64 \times 3$ images (Section 5); the paper reports no experiment with discrete actions.
