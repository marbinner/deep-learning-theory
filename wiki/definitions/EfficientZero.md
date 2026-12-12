---
type: definition
kind: procedure
family: rl-algorithm
summary: "A model-based reinforcement learning algorithm built on MuZero that reaches superhuman scores on the Atari 100k benchmark, 100 thousand environment steps per game, with three changes to MuZero."
axis: algorithm
source: "[[ye2021mastering]]"
locator: "Sections 4.1 to 4.3, Equations (4) and (6), Appendix A.1"
variant-of: "[[MuZero]]"
approach: model-based
on-policy:
value-function: yes
world-model: yes
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**EfficientZero** is a model-based reinforcement learning algorithm built on [[MuZero]]: it plans with a Monte Carlo tree search over a learned model, stores the trajectories of those plays in a replay buffer, and changes MuZero in three places. Following the source, let the observation at step $t$ be $c_t$, its hidden state $s_t = h(c_t)$ under the representation network $h$, $\hat{s}_{t+1} = g(s_t, a_t)$ the next hidden state that the dynamics network $g$ predicts from state $s_t$ and action $a_t$, $u_t$ the reward the environment gives, $\gamma$ the discount and $\boldsymbol{\pi}_t$ the search policy, with the letters of the [[MuZero]] entry. First, the dynamics network is supervised by a self-supervised consistency loss that pulls the state it predicts towards the representation of the next observation, in a SimSiam framework with two projector networks $P_1$ and $P_2$:

$$\mathcal{L}_{\mathrm{similarity}}(s_{t+1}, \hat{s}_{t+1}) = \mathcal{L}_2\bigl(\operatorname{sg}\bigl(P_1(s_{t+1})\bigr),\, P_2\bigl(P_1\bigl(\hat{s}_{t+1}\bigr)\bigr)\bigr),$$

where the source applies the dynamics network recurrently so that $\hat{s}_{t+1}, \dots, \hat{s}_{t+5}$ are each pulled towards their own $s$, $\mathcal{L}_2$ is the negative cosine similarity loss, and the stop-gradient $\operatorname{sg}$ holds the target branch $P_1(s_{t+1})$ constant, so that the gradient trains the branch through $\hat{s}_{t+1}$. Second, instead of the sum of per-step reward predictions, the value prefix $\sum_{i=0}^{N-1}\gamma^{i} r^i_t$, the discounted sum of the rewards $r^i_t$ that the model predicts over the unrolled steps, is predicted end to end from the unrolled states $(s_t, \hat{s}_{t+1}, \dots, \hat{s}_{t+N-1})$ by an LSTM. Third, the value target is corrected off-policy: of the stale observed rewards of a trajectory only the first $J$ are used, and the search value $\hat{\nu}^{\,\mathrm{MCTS}}_{t+J}$ at the root of a new search from $s_{t+J}$ with the current policy replaces the bootstrapped value,

$$z_t = \sum_{i=0}^{J-1}\gamma^{i} u_{t+i} + \gamma^{J}\, \hat{\nu}^{\,\mathrm{MCTS}}_{t+J},$$

with $J \leq N$ and the older the sampled trajectory, the smaller $J$. The parameters are trained on the mean over the $N$ unrolled steps of the loss

$$\mathcal{L}_t = \mathcal{L}(u_t, r^0_t) + \lambda_1\, \mathcal{L}(\boldsymbol{\pi}_t, \mathbf{p}^0_t) + \lambda_2\, \mathcal{L}(z_t, v^0_t) + \lambda_3\, \mathcal{L}_{\mathrm{similarity}}(s_{t+1}, \hat{s}_{t+1}) + \lambda \lVert \theta \rVert^2,$$

where $\mathcal{L}(u_t, r^0_t)$ is the reward loss between the reward $u_t$ from the environment and the predicted value prefix $r^0_t$, $\mathcal{L}(\boldsymbol{\pi}_t, \mathbf{p}^0_t)$ and $\mathcal{L}(z_t, v^0_t)$ the losses of the search policy and of the value target, and $\lambda \lVert \theta \rVert^2$ the $L_2$ penalty on the trainable parameters $\theta$ of the networks.

> [!notation]
> - $c_t$ — the observation of the environment at step $t$: the image the algorithm reads.
> - $s_t$ — the hidden state at step $t$: the output of the representation network $h$ on the observation $c_t$.
> - $\hat{s}_{t+k}$ — the hidden state the dynamics network predicts $k$ steps ahead: $\hat{s}_{t+1} = g(s_t, a_t)$, and further states from iterating it.
> - $h$ — the representation network: it maps an observation to its hidden state; the source writes it with a calligraphic H.
> - $g$ — the dynamics network: it maps a hidden state and an action to a predicted next hidden state; the source writes it with a calligraphic G.
> - $a_t$ — the action taken at step $t$.
> - $u_t$ — the reward the environment gives at step $t$.
> - $r^0_t$ — the value prefix at step $t$: the sum of the predicted rewards over the unrolled steps, discounted, which the reward-prediction network of the source reads off with its hidden state carried over from the previous step.
> - $\mathbf{p}^0_t$ — the policy the network predicts from the hidden state $s_t$; the source writes it as `p` with the subscript $t$.
> - $v^0_t$ — the value the network predicts from the hidden state $s_t$; the source writes it as `v` with the subscript $t$.
> - $\boldsymbol{\pi}_t$ — the search policy: the visit-count distribution of the Monte Carlo tree search over the actions at the root.
> - $z_t$ — the value target at step $t$: the $J$ observed rewards plus the search value at $s_{t+J}$, discounted.
> - $\hat{\nu}^{\,\mathrm{MCTS}}_{t+J}$ — the root value of the Monte Carlo tree search expanded from $s_{t+J}$ with the current policy.
> - $\gamma$ — the discount factor.
> - $N$ — the unroll depth: the number of steps of the value prefix in training and the horizon $k$ of the value target without correction.
> - $J$ — the length of the observed part of the off-policy value target, $J \leq N$, smaller for older trajectories; the source writes it $l$.
> - $P_1$, $P_2$ — the two projector networks of the consistency loss, multi-layer perceptrons.
> - $\operatorname{sg}$ — the stop-gradient: the value passes forward through it and no gradient passes back; the source writes `sg`.
> - $\lambda_1$, $\lambda_2$, $\lambda_3$ — the weights of the policy, the value and the consistency losses; $\lambda$ the strength of the $L_2$ penalty.

```quote
In this work, we propose EfficientZero, a model-based RL algorithm that achieves high performance with limited data. Our proposed method is built on MuZero. We make three critical changes: (1) use self-supervised learning to learn a temporally consistent environment model, (2) learn the value prefix in an end-to-end manner, thus helping to alleviate the compounding error in the model, (3) use the learned model to correct off-policy value targets. [...] Formally, we propose to use the following value target: [...] where $l<=k$ and the older the sampled trajectory, the smaller the $l$. $\nu^{\text{MCTS}}(\text{s}_{t+l})$ is the root value of the MCTS tree expanded from $s_{t+l}$ with the current policy, as MuZero non-Reanalyze does.
```

## Remarks

- The letters follow the [[MuZero]] entry, which this entry varies: the source writes its observations `o_{t}` where the entry writes $c_t$, because $o$ is reserved in this wiki for an order of growth; its representation and dynamics functions, which it writes with a calligraphic H and G, where the entry writes $h$ and $g$, because the calligraphic H is reserved for a reproducing kernel Hilbert space; its predicted policy `p_{t}` and value `v_{t}` where the entry writes $\mathbf{p}^0_t$ and $v^0_t$; its search value, which it writes with a plain Greek `nu` at step `t+l`, where the entry writes the hat-marked $\hat{\nu}$, the hat marking an estimate; its unroll depth `k` and its off-policy horizon `l` where the entry writes $N$ and $J$, because $k$ and $l$ are reserved; and its penalty coefficient `c` where the entry writes $\lambda$. The source's similarity loss is written as the two-argument loss $\mathcal{L}_{2}$ of the stop-gradient $sg$ applied to the first projector at $s_{t+1}$ and of the second projector at the first projector applied to $\hat{s}_{t+1}$, where it calls $\mathcal{L}_{2}$ the negative cosine similarity loss and `sg` the stopping of gradients; this note keeps the loss as the source writes it, $\mathcal{L}_2$ over the two projector outputs with the stop-gradient $\operatorname{sg}$ on the target branch $P_1(s_{t+1})$ alone, so the gradient trains the dynamics network through the branch at $\hat{s}_{t+1}$. The projector $P_1$ is a 3-layer and $P_2$ a 2-layer MLP, hidden dimension 512 and output 1024, with batch normalization between all but the last layer (Appendix A.1).
- `on-policy` is left empty: the actions are played from the search over the current parameters, but the model is fitted to trajectories of earlier parameters held in a replay buffer, and the source never says whether the algorithm is on- or off-policy, as the MuZero paper does not either.
- `action-space: discrete`: the Atari experiments use the discrete actions of the games, and on the DMControl experiments the source discretizes each continuous dimension into 5 slots, the discretization MuZero uses, because the MCTS-based methods cannot deal with a continuous action space, so the algorithm acts over a discrete set in every setting of the paper and the property names no continuous action space (Sections 5.1 and 5.2).
- `trust-region: none` and `baseline: none` for the same reason as on [[MuZero]]: the algorithm fits predictions to search targets and constrains no step of a policy, and subtracts no baseline.
- The Atari training uses momentum SGD with learning rate 0.2 falling to 0.02 at 100k steps, weight decay $10^{-4}$, minibatch 256, 120k training steps of which the first 100k collect data, 50 MCTS simulations per move and 5 unrolled steps, with the discount $0.997^{4}$ (Table 6, Appendix A.1). These are the hyperparameters of the reported experiments, not of the definition.
- The reported results are 194.3% mean and 109.0% median human-normalized score on the [[Atari 100k]] benchmark (three runs with 32 evaluation seeds; the abstract and Table 1 give these, the text of Section 5.2 gives 1.904 mean and 1.160 median), and state-of-the-art on three low-dimensional DMControl 100k tasks (Sections 5.1 and 5.2, Tables 1 and 2).
