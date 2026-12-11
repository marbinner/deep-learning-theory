---
type: definition
kind: procedure
family: rl-algorithm
summary: "A model-based agent that learns an action model and a value model on trajectories imagined in the latent space of a world model learned from experience."
axis: algorithm
source: "[[hafner2020dream]]"
locator: "Section 3 and Algorithm 1"
approach: model-based
value-function: yes
world-model: yes
trust-region: none
baseline: none
action-space: [continuous, discrete]
review: draft
---

**Dreamer** is a model-based reinforcement learning agent that learns a latent dynamics model of its environment from a dataset of past experience and learns its behaviour inside that model: an action model and a value model are trained on trajectories imagined in the compact latent state space, with the world model held fixed, and the action model is then executed in the environment to collect new experience. The world model consists of a representation model, which encodes the current observation together with the previous state and action into the state, a transition model $q(s_{\tau+1} \mid s_\tau, a_\tau)$ and a reward model $q(r_\tau \mid s_\tau)$. An imagined trajectory starts from the model state of a sequence drawn from the dataset and follows, for $J$ steps,

$$s_{\tau+1} \sim q(s_{\tau+1} \mid s_\tau, a_\tau), \qquad r_\tau \sim q(r_\tau \mid s_\tau), \qquad a_\tau \sim q_\xi(a_\tau \mid s_\tau), \qquad \tau = 1, \dots, J.$$

The value estimate of an imagined state is an exponentially weighted average of $k$-step estimates that use the value model beyond $k$ steps,

$$V_\kappa(s_\tau) := (1-\kappa)\sum_{k=1}^{J-1}\kappa^{k-1}V^k(s_\tau) + \kappa^{J-1}V^J(s_\tau),$$

$$V^k(s_\tau) := \mathbb{E}\Big(\sum_{n=\tau}^{h-1}\gamma^{n-\tau}r_n + \gamma^{h-\tau}v_\psi(s_h)\Big), \qquad h := \min(\tau+k,\ J+1),$$

and the action and value models are updated by

$$\max_{\xi}\ \mathbb{E}\Big(\sum_{\tau=1}^{J+1}V_\kappa(s_\tau)\Big), \qquad \min_{\psi}\ \mathbb{E}\Big(\sum_{\tau=1}^{J+1}\frac{1}{2}\big(v_\psi(s_\tau)-V_\kappa(s_\tau)\big)^2\Big),$$

where the expectations are over imagined trajectories and the value model's targets are treated as constants. The action model is a tanh-transformed Gaussian for continuous actions; for the discrete-action experiments (Atari and DeepMind Lab) it predicts the logits of a categorical distribution, and its sampling is reparameterized for continuous actions and latent states, with straight-through gradients for the discrete case, and the gradient of the first objective reaches $\xi$ through the sampled actions, the transitions and the rewards; the value model regresses the value estimates. The world model is learned from the dataset of experience — any learning objective can be incorporated, and the paper's experiments use reconstruction unless specified — and is held fixed while the behaviour is learned; the method computes the gradient of the behaviour objective analytically through the learned dynamics, which are differentiable neural networks.

> [!notation]
> - $s$ — a model state: the compact latent state that the world model predicts from.
> - $a$ — an action.
> - $r$ — a reward.
> - $q$ — a distribution of the world model or of the action model, an approximation to the distribution that generates the observations and rewards of the environment.
> - $\xi$ — the parameters of the action model.
> - $\psi$ — the parameters of the value model.
> - $v_\psi(s)$ — the value model: its estimate of the discounted sum of imagined rewards from the state $s$.
> - $V_\kappa(s)$ — the value estimate of the state $s$: the exponentially weighted average of the $k$-step estimates.
> - $\kappa$ — the weight of that average.
> - $\gamma$ — the discount factor.
> - $\tau$ — the time step of an imagined trajectory, from $1$ to $J+1$.
> - $J$ — the imagination horizon: the number of steps of an imagined trajectory, whose states are $s_1, \dots, s_{J+1}$.
> - $h$ — the step at which a $k$-step estimate stops and uses the value model.

```quote
Dreamer learns long-horizon behaviors in the compact latent space of a learned world model by efficiently leveraging the neural network latent dynamics. For this, we propagate stochastic gradients of multi-step returns through neural network predictions of actions, states, rewards, and values using reparameterization. [...] Consider imagined trajectories with a finite horizon $H$. Dreamer uses an actor critic approach to learn behaviors that consider rewards beyond the horizon. We learn an action model and a value model in the latent space of the world model for this.
```

## Remarks

- The source writes the imagination horizon `H`, the weight of the exponentially weighted average `λ` and the value estimate `V_λ`; this note writes $J$ for the horizon and $\kappa$ for the weight, because $\lambda$ is the wiki's symbol for the strength of a penalty and $H$ is its symbol for the Hessian.
- The source writes the parameters of the action and value models `φ` and `ψ`; this note writes $\xi$ for the parameters of the action model, because $\varphi$ is the wiki's symbol for an activation function, and keeps $\psi$.
- The source writes the expectation under `q_θ, q_φ`, with `θ` the parameters of the world model; this note writes $\mathbb{E}$ and says that it is over imagined trajectories.
- The value model is trained on imagined rewards only, and the paper predicts the discount factor from the latent state in tasks with early termination, to weight each time step by the cumulative product of the predicted factors (Section 3).
- The source numbers the steps of an imagined trajectory from the time step `t` at which it starts to `t+H`, and sums over its `H+1` states; this note numbers them from $1$ to $J+1$.
- The paper does not say whether Dreamer is on-policy or off-policy, so this note leaves that property empty.
- Dreamer is evaluated on 20 continuous control tasks of the DeepMind Control Suite with image observations, and on a subset of Atari games and on the object-collection level of [[DeepMind Lab]], with discrete actions and early termination (Section 6, Appendix C).
