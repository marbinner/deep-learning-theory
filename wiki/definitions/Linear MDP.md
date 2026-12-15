---
type: definition
kind: object
summary: "An episodic MDP whose transition kernels and expected rewards are linear in a known state-action feature vector of dimension m."
axis: [data, target, architecture]
source: "[[jin2020pessimism]]"
locator: "Definition 4.3; Section 2.1"
review: draft
---

An episodic **linear MDP** is an episodic Markov decision process with horizon $T$, state space $\mathcal{S}$, action space $\mathcal{A}$, transition kernels $P_h$, and reward functions $r_h:\mathcal{S}\times\mathcal{A}\to[0,1]$ that admits a known feature map $\psi:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$ with $\lVert\psi(s,a)\rVert\le1$ such that, at every step $h=1,\dots,T$, there are an unknown vector $\omega_h\in\mathbb{R}^m$ and unknown signed vector measures $\varrho_h$ over $\mathcal{S}$ satisfying

$$P_h(s'\mid s,a)=\psi(s,a)^\top\varrho_h(s'),\qquad \mathbb{E}\bigl[r_h(s,a)\mid s,a\bigr]=\psi(s,a)^\top \omega_h$$

for every state-action pair $(s,a)$ and next state $s'$, and $\max\{\lVert\varrho_h(\mathcal{S})\rVert,\lVert \omega_h\rVert\}\le\sqrt{m}$. Here $\lVert\varrho_h(\mathcal{S})\rVert=\int_{\mathcal{S}}\lVert\varrho_h(s')\rVert\,\mathrm{d}s'$.

```quote
We say an episodic MDP $({\mathcal{S}},\mathcal{A},H,\mathcal{P},r)$ is a linear MDP with a known feature map $\phi:{\mathcal{S}}\times\mathcal{A}\to\mathbb{R}^{d}$ if there exist $d$ unknown (signed) measures ${\mu}_{h}=(\mu_{h}^{(1)},\ldots,\mu_{h}^{(d)})$ over ${\mathcal{S}}$ and an unknown vector $\theta_{h}\in\mathbb{R}^{d}$ such that

$\displaystyle\mathcal{P}_{h}(x^{\prime}{\,|\,}x,a)=\langle\phi(x,a),\mu_{h}(x^{\prime})\rangle,\quad\mathbb{E}\bigl[r_{h}(s_{h},a_{h})\,\big|\,s_{h}=x,a_{h}=a\bigr]=\langle\phi(x,a),\theta_{h}\rangle$

(4.4)

for all $(x,a,x^{\prime})\in{\mathcal{S}}\times\mathcal{A}\times{\mathcal{S}}$ at each step $h\in[H]$. Here we assume $\|\phi(x,a)\|\leq 1$ for all $(x,a)\in{\mathcal{S}}\times\mathcal{A}$ and $\max\{\|\mu_{h}({\mathcal{S}})\|,\|\theta_{h}\|\}\leq\sqrt{d}$ at each step $h\in[H]$, where with an abuse of notation, we define $\|\mu_{h}({\mathcal{S}})\|=\int_{{\mathcal{S}}}\|\mu_{h}(x)\|\,{\mathrm{d}}x$.
```

> [!notation]
> - $T$ — the horizon: the number of steps of an episode.
> - $h$ — a step index of an episode.
> - $\mathcal{S}$ — the finite state space.
> - $\mathcal{A}$ — the action space.
> - $\psi$ — the known feature map of the linear MDP.
> - $P_h$ — the transition kernel at step `h`.
> - $r_h$ — the reward function at step `h`.
> - $\omega_h$ — the unknown reward coefficient vector at step `h`.
> - $\varrho_h$ — the unknown signed vector measure over next states at step `h`.
> - $s$ — a state of the MDP.
> - $a$ — an action available at a state.

## Remarks

- The source writes the feature map as `\phi`, the feature dimension as `d`, the horizon as `H`, the reward coefficient as `\theta_{h}` and the vector measure as `\mu_{h}`; this note writes $\psi$, $m$, $T$, $\omega_h$ and $\varrho_h$, because $\varphi$ is the wiki's activation, $d$ its input dimension, $H$ the Hessian, $\theta$ the parameters and the letter mu denotes the batch distribution.
- The feature map is fixed and known; the linearity makes the action-value functions of all policies linear in $\psi(s,a)$ at each step, so the parameter of a Bellman backup can be estimated from observed feature vectors.