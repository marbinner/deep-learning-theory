---
type: definition
kind: procedure
family: rl-algorithm
summary: "A policy that is a causally masked transformer over returns-to-go, states and actions, trained by supervised action prediction and prompted with a desired return at test time."
axis: algorithm
source: "[[chen2021decision]]"
locator: "Abstract and Section 3"
on-policy: false
value-function: false
world-model: false
trust-region: none
baseline: none
action-space: [discrete, continuous]
review: draft
---

**Decision Transformer** is a policy for reinforcement learning that is a causally masked transformer over a sequence of returns-to-go, states and actions, trained by supervised prediction of each action from the tokens before it and prompted at test time with a desired return. With $T$ the last step of an episode, $r_t$ the reward received at step $t$, $s_t$ the state and $a_t$ the action, the return-to-go from step $t$ is

$$G_t = r_t + r_{t+1} + \dots + r_T,$$

and a trajectory is the interleaved sequence

$$\tau = (G_1, s_1, a_1, G_2, s_2, a_2, \dots, G_T, s_T, a_T).$$

The model reads the last $C$ timesteps of a trajectory, $3C$ tokens, one token for each modality at each timestep; the returns-to-go and actions are projected to the embedding dimension by a linear layer of their own, the state by a linear layer or, for visual inputs, by a convolutional encoder, each followed by layer normalization, and one learned embedding per timestep is added. For the parameters $\theta$, the training objective is

$$\mathcal{L}(\theta) = \frac{1}{C} \sum_{k=1}^{C} \ell\bigl( f(G_{1:k}, s_{1:k}, a_{1:k-1}; \theta), a_k \bigr),$$

where $f$ maps the tokens up to $s_k$ to the predicted action, and $\ell$ is the cross-entropy loss for discrete actions and the squared error for continuous ones. At test time the model is given the desired return as its first return-to-go token together with the starting state, and after each step the target return is decreased by the reward that was received.

> [!notation]
> - $T$ — the index of the last step of an episode.
> - $s_t$ — the state of the environment at step $t$.
> - $a_t$ — the action taken at step $t$.
> - $r_t$ — the reward received at step $t$.
> - $G_t$ — the return-to-go from step $t$: the sum of the rewards from step $t$ to the end of the episode.
> - $\tau$ — a trajectory: the interleaved sequence of returns-to-go, states and actions.
> - $C$ — the context length: the number of timesteps that the model reads, and so $3C$ tokens.

```quote
In particular, we present Decision Transformer, an architecture that casts the problem of RL as conditional sequence modeling. Unlike prior approaches to RL that fit value functions or compute policy gradients, Decision Transformer simply outputs the optimal actions by leveraging a causally masked Transformer. By conditioning an autoregressive model on the desired return (reward), past states, and actions, our Decision Transformer model can generate future actions that achieve the desired return. [...] As a result, instead of feeding the rewards directly, we feed the model with the returns-to-go $\widehat{R}_{t}=\sum_{t^{\prime}=t}^{T}r_{t^{\prime}}$.
```

## Remarks

- The source writes the returns-to-go as `\widehat{R}_t` and the last step of an episode as `T`; this note writes $G_t$, because $\hat R$ is the wiki's empirical risk, and keeps $T$.
- The source reads the last `K` timesteps, `3K` tokens in all, and learns one embedding per timestep rather than one per token, so that one timestep corresponds to three tokens (Section 3).
- On the Atari experiments the source replaces the layer normalization applied after each modality embedding with a hyperbolic tangent, and reports that this made no significant difference to performance (Appendix A.1).
- The paper trains the model on a fixed offline dataset of trajectories of arbitrary policies and improves on them by conditioning generation on a desired return, without fitting or optimizing a value function (Sections 2.1 and 3).
- A variant in the paper also predicts the return-to-go tokens, so that the transformer acts as a critic, on the Key-to-Door environment (Section 5.5).