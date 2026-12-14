---
type: definition
kind: procedure
family: rl-algorithm
summary: "An agent that learns a compressed model of its environment — a variational autoencoder over frames and a recurrent network over latent vectors — and a small controller trained inside or on top of it."
axis: algorithm
source: "[[ha2018world]]"
locator: "Sections 2, 3 and 4; Appendix A"
approach: model-based
on-policy:
value-function: no
world-model: yes
trust-region: none
baseline: none
action-space: [continuous, discrete]
review: draft
---

**World models**, in the sense this entry gives, is an agent made of three learned components, a vision model $V$, a memory model $M$ and a controller $C$: $V$ is a convolutional variational autoencoder that compresses each observed frame into a latent vector $z$, $M$ is a recurrent network with a mixture-density-network output layer that predicts the distribution of the next latent vector given the action and its own hidden state, and $C$ is a single linear layer that maps the concatenation of the latent vector and the hidden state to the action,

$$a_t = C\bigl([z_t\ h_t]\bigr), \qquad z_{t+1} \sim P(\cdot \mid a_t, z_t, h_t),$$

$C$ being found by the evolution strategy CMA-ES, which evolves a population of controllers by the cumulative reward of their rollouts. $V$ and $M$ are trained on a dataset of rollouts of a random policy — $V$ by minimizing the reconstruction error with a Kullback–Leibler term, $M$ by teacher forcing — and $C$ is trained after them, alone. The agent can be trained either on features extracted from $M$, as in the CarRacing-v0 experiment, or entirely inside a virtual environment wrapped around $M$ itself, as in the VizDoom experiment, where $M$ also predicts whether the agent has died so that the virtual environment is a complete replacement of the real one. The temperature $\tau$ of sampling from $M$ controls how stochastic the virtual environment is: a higher $\tau$ makes the dream environment more difficult and helps prevent $C$ from taking advantage of the imperfections of the world model, and pushed too far it makes the virtual environment too difficult to learn anything, so $\tau$ is a hyper-parameter to tune.

> [!notation]
> - $V$ — the vision model: the convolutional variational autoencoder that compresses each observed frame into the latent vector $z$.
> - $M$ — the memory model: the recurrent network with a mixture-density-network output layer that predicts the distribution of the next latent vector.
> - $C$ — the controller: the single linear layer that maps the concatenation of the latent vector and the hidden state to the action.
> - $z$ — the latent vector: the compressed code that $V$ assigns to a frame, of dimension $N_z$ — the size the source gives for the vectors the encoder outputs and $z$ is sampled from, $32$ in CarRacing-v0 and $64$ in VizDoom; $z_t$ is the latent vector at step $t$.
> - $N_z$ — the dimension of the latent vector: the size the source gives for the vectors the encoder outputs and from which $z$ is sampled; $32$ in CarRacing-v0, $64$ in VizDoom.
> - $h_t$ — the hidden state of $M$ at step $t$: the recurrent state that carries the history, and the second half of the controller's input.
> - $a_t$ — the action at step $t$: the output of $C$, clipped to the range of the environment.
> - $P$ — the distribution that $M$ models: the next latent vector given the action and the current latent vector and hidden state; in the VizDoom experiment $M$ also predicts the death event.
> - $\tau$ — the temperature of sampling from $M$: a higher $\tau$ makes the predicted distribution more spread and helps prevent $C$ from taking advantage of the imperfections of the world model; pushed too far it makes the virtual environment too difficult to learn anything.

```quote
We present a simple model inspired by our own cognitive system. In this model, our agent has a visual sensory component that compresses what it sees into a small representative code. It also has a memory component that makes predictions about future codes based on historical information. Finally, our agent has a decision-making component that decides what actions to take based only on the representations created by its vision and memory components.
```

## Remarks

- The source writes the controller as `a_t = W_c [z_t h_t] + b_c`, with `W_c` and `b_c` its weight matrix and bias; this note writes it as the linear layer $C$ applied to the concatenation, because the wiki reserves $W$ and $b$ for the weight matrix and the bias of a layer. The source writes the time step `t`; this note keeps $t$, although the wiki reserves $t$ for training time, because the three components are indexed by the step of a rollout and the source's own text uses it throughout. The source writes the hidden state `h`, the latent vector `z`, the temperature `\tau` and the action `a_t`; this note keeps them, as [[PlaNet]] writes $h_\tau$ for its deterministic state. The source writes the density of the next latent vector as `p(z)` and its conditional form as `P(z_{t+1}\;|\;a_{t},z_{t},h_{t})`; this note writes $P$ for it, because $p$ is the wiki's symbol for the number of parameters. The source gives the latent dimension as the size `N_z` of the vectors `\mu` and `\sigma` that the encoder outputs — $32$ in Car Racing and $64$ in Doom — and this note assigns that dimension to $z$, which it samples from; the CarRacing procedure writes `z\in\mathcal{R}^{32}` (Section 3.2).
- The entry follows the source, which trains $V$ and $M$ on a dataset of $10{,}000$ rollouts of a random policy and then trains $C$ by CMA-ES on fresh rollouts — in the real environment for CarRacing-v0, inside the virtual environment for VizDoom — and says nothing about whether the procedure is on-policy or off-policy; the catalogue property `on-policy` is therefore left empty.
- `value-function` is `no`, `trust-region` is `none` and `baseline` is `none`: the paper has no value function anywhere — the controller is a linear map, trained by CMA-ES — and its algorithm keeps no step close to a previous policy and subtracts nothing from the return to reduce variance; the controller objective is the expected cumulative reward of the rollouts.
- `action-space` is `[continuous, discrete]`: CarRacing-v0 is a continuous-control task (steering, acceleration, braking), and in VizDoom the discrete actions are converted into a continuous action space between $-1$ and $1$ and divided into thirds (Appendix A.3).
- The source gives no name to the whole agent; "World models" is the name of the paper and of its title, and the hub [[Reinforcement learning]] plans the entry under that name. The paper's title in the NeurIPS 2018 proceedings is "Recurrent World Models Facilitate Policy Evolution"; the note describes the arXiv version, arXiv:1803.10122.
- The temperature $\tau$ is not a hyper-parameter of the controller but of sampling from $M$: the source finds that a higher $\tau$ helps prevent $C$ from taking advantage of the imperfections of the world model, and that pushing it too high makes the virtual environment too difficult to learn from, and reports the trade-off in Table 2, where the best score on the actual environment, $1092 \pm 556$, is at $\tau = 1.15$ while at $\tau = 0.10$ the virtual score is $2086 \pm 140$ and the actual one only $193 \pm 58$.
- The controller is trained by CMA-ES with a population of $64$ and $16$ rollouts each (Appendix A.4).