---
type: paper
title: "World Models."
authors: [David Ha, Jürgen Schmidhuber]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018), as \"Recurrent World Models Facilitate Policy Evolution\""
arxiv: "1803.10122"
summary: "An agent of three learned components — a variational autoencoder over frames, a recurrent network over latent vectors, and a linear controller trained by CMA-ES — that solves CarRacing-v0 and trains entirely inside its own dream."
review: draft
---

## What it shows

The note describes the arXiv version, arXiv:1803.10122; the same work appears in the NeurIPS 2018 proceedings under the title "Recurrent World Models Facilitate Policy Evolution" (pages 2450–2462), and an interactive version is at https://worldmodels.github.io.

- Splits an agent into a large world model and a small controller: a variational autoencoder $V$ compresses each observed frame into a latent vector $z$, an MDN-RNN $M$ models the distribution $P(z_{t+1} \mid a_t, z_t, h_t)$ of the next latent vector given the action and the recurrent hidden state, and a single linear layer $C$ maps the concatenation $[z_t\ h_t]$ to the action (Sections 2.1–2.3, Equations (1)).
- On CarRacing-v0, the controller sees only $z_t$ and scores 632 ± 251, with a hidden layer 788 ± 141; with $z_t$ and $h_t$ it scores 906 ± 21 over 100 trials, above the 900 that solves the task, and the paper reports the first solution to it (Section 3.3, Table 1).
- On VizDoom Take Cover, the world model additionally predicts death so that the agent can be trained entirely inside a virtual environment wrapped around $M$, with no real frames rendered during training; the policy transfers to the actual environment at about 1100 time steps survived, far beyond the 750 required (Sections 4.1–4.4, Table 2).
- The temperature $\tau$ of sampling from the MDN-RNN trades exploitability of the world model's imperfections against learnability: at $\tau = 0.10$ the virtual score is 2086 ± 140 but the actual score only 193 ± 58, while at $\tau = 1.15$ the actual score is 1092 ± 556, the best in the paper (Section 4.5, Table 2).

> [!notation]
> - $V$ — the vision model: the convolutional variational autoencoder that compresses each observed frame into the latent vector $z$.
> - $M$ — the memory model: the recurrent network with a mixture-density-network output layer that predicts the distribution of the next latent vector.
> - $C$ — the controller: the single linear layer that maps the concatenation of the latent vector and the hidden state to the action.
> - $z$ — the latent vector: the compressed code that $V$ assigns to a frame; $z_t$ is the latent vector at step $t$.
> - $h_t$ — the hidden state of $M$ at step $t$: the recurrent state that carries the history.
> - $a_t$ — the action at step $t$: the output of $C$.
> - $P$ — the distribution that $M$ models: the next latent vector given the action and the current latent vector and hidden state.
> - $\tau$ — the temperature of sampling from $M$.

## Limits

The paper reports no theoretical guarantee: its claims are scores on two simulated environments — CarRacing-v0 and VizDoom Take Cover — over 100 random trials, and the authors note that the world model is exploitable by the controller because it is only an approximate probabilistic model of the environment, the controller finding adversarial policies that fool the dynamics model (Section 4.5). The authors report that they did not attempt to train the agent in the actual VizDoom environment, which they used only to collect training data with a random policy (Appendix A.5); the policy trained in the dream is deployed into the actual environment for evaluation (Section 4.4). The paper also notes that the VAE is trained unsupervised and may encode task-irrelevant detail, and that the LSTM-based world model has limited capacity and suffers from catastrophic forgetting (Section 7).