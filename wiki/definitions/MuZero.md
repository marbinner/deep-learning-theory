---
type: definition
kind: procedure
family: rl-algorithm
summary: "A model-based algorithm that plans by a Monte Carlo tree search over a learned model of the policy, the value and the reward, and trains that model end to end on the search's own targets."
axis: algorithm
source: "[[schrittwieser2020mastering]]"
locator: "Section 3, Equation (1) and Figure 1"
variant-of: "[[AlphaZero]]"
approach: model-based
on-policy:
value-function: yes
world-model: yes
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**MuZero** is a model-based reinforcement learning algorithm that plans with a Monte Carlo tree search over a learned model $\mu_\theta$ of the environment and trains that model on the targets of its own search. The model takes the past observations $c_1, \dots, c_t$ and a candidate action sequence and predicts three quantities at each of $N$ hypothetical steps ahead: the policy $\mathbf{p}^k_t$, the value $v^k_t$ and the immediate reward $r^k_t$. It is three functions of the parameters $\theta$: a representation function $h_\theta$ that turns the past observations into the root hidden state $s^0$, a deterministic dynamics function $g_\theta$ that carries a hidden state and a candidate action to a reward and a next hidden state, and a prediction function $e_\theta$ that reads a policy and a value from a hidden state,

$$s^0 = h_\theta(c_1, \dots, c_t), \qquad r^k,\, s^k = g_\theta(s^{k-1}, a^k), \qquad \mathbf{p}^k,\, v^k = e_\theta(s^k),$$

so that the hidden state $s^k$ has no meaning as a state of the environment and is trained only to predict the policy, the value and the reward. The search over the model returns a policy $\boldsymbol{\pi}_t$ and a value $\hat{\nu}_t$ at each real step $t$, and an action $a_{t+1} \sim \boldsymbol{\pi}_t$ is played; the trajectories of those plays are stored in a replay buffer, from which sequences are sampled, and the parameters are trained end to end by backpropagation-through-time on

$$\ell_t(\theta) = \sum_{k=0}^{N} \ell^{r}(u_{t+k}, r^k_t) + \ell^{v}(z_{t+k}, v^k_t) + \ell^{p}(\boldsymbol{\pi}_{t+k}, \mathbf{p}^k_t) + \lambda \lVert \theta \rVert^2,$$

where $u_{t+k}$ is the reward observed after $k$ real steps and $z_{t+k}$ the value target, the $J$-step return of Section 3 of the source, bootstrapped from the search value; $\ell^r$, $\ell^v$ and $\ell^p$ are losses for the reward, the value and the policy, and $\lambda$ the strength of the $L_2$ penalty on the parameters.

> [!notation]
> - $\mu_\theta$ — the learned model of the environment: the representation, dynamics and prediction functions together, with the parameters $\theta$.
> - $c_t$ — an observation of the environment at step $t$: the input the representation function reads, such as an image of the board or of the Atari screen.
> - $a_t$ — an action at step $t$: what the agent plays in the environment, and what the dynamics function is given as a candidate inside the model.
> - $s^k$ — a hidden state of the model at hypothetical step $k$: $s^0$ the root, from the observations, and $s^k$ from the previous hidden state and the candidate action.
> - $g_\theta$ — the dynamics function: the recurrent, deterministic part of the model, which returns an immediate reward and a new hidden state from the previous hidden state and a candidate action.
> - $h_\theta$ — the representation function: the part of the model that encodes the past observations into the root hidden state.
> - $e_\theta$ — the prediction function: the part of the model that returns a policy and a value from a hidden state.
> - $\mathbf{p}^k_t$ — the policy the model predicts at hypothetical step $k$ from step $t$: a distribution over the actions, trained towards the search policy.
> - $v^k_t$ — the value the model predicts at hypothetical step $k$ from step $t$: its estimate of the discounted sum of the future rewards.
> - $r^k_t$ — the immediate reward the model predicts at hypothetical step $k$ from step $t$.
> - $\boldsymbol{\pi}_t$ — the search policy at step $t$: the distribution over the actions that the Monte Carlo tree search returns, proportional to the visit count of each action at the root.
> - $\hat{\nu}_t$ — the value the search returns at step $t$: its estimate of the value of the state it starts from.
> - $u_t$ — the reward the environment gives at step $t$: the true observed reward.
> - $z_t$ — the value target at step $t$: the $J$-step return of the observed rewards, bootstrapped from the search value.
> - $N$ — the unroll depth: the number of hypothetical steps the model is unrolled for in training, which is $5$ in every experiment of the paper; the paper does not fix the depth the search reaches.
> - $J$ — the bootstrap horizon of the value target, in steps of the observed rewards.

```quote
Given such a model, it is possible to search over hypothetical future trajectories [...] Specifically, we use an MCTS algorithm similar to AlphaZero's search, generalized to allow for single agent domains and intermediate rewards [...] The MCTS algorithm outputs a recommended policy $\pi_{t}$ and estimated value $\nu_{t}$. An action $a_{t+1}\sim\pi_{t}$ is then selected. [...] All parameters of the model are trained jointly to accurately match the policy, value, and reward, for every hypothetical step $k$, to corresponding target values observed after $k$ actual time-steps have elapsed. [...] However, unlike AlphaZero, we allow for long episodes with discounting and intermediate rewards by bootstrapping $n$ steps into the future from the search value [...] Finally, an L2 regularization term is also added, leading to the overall loss: [...] where $l^{r}$, $l^{v}$, and $l^{p}$ are loss functions for reward, value and policy respectively.
```

## Remarks

- The source writes the search policy as `\pi_{t}` in the plain Greek letter and the search value as `\nu_{t}`; this note writes the policy $\boldsymbol{\pi}_t$ bold, as [[AlphaZero]] does, because $\pi$ is the ratio of the circumference of a circle to its diameter in this wiki. The source's hidden states are written `s^{k}` with a superscript, its observations `o_{1},...,o_{t}`, its true rewards `u_{t}`, its predicted rewards `r^{k}_{t}`, its value target `z_{t}` and its unroll depth `K`; the note keeps $s^{k}$, $u_{t}$, $r^{k}_{t}$ and $z_{t}$. Four letters the wiki's registry gives to other things are renamed: the source's observations `o_{t}` become $c_t$, because the registry gives $o$ to the order of growth; its unroll depth `K` becomes $N$, because the registry gives $K$ to a kernel; its prediction function `f_{\theta}` becomes $e_\theta$, because the registry gives $f$ to the function the model computes; and its $n$-step horizon `n` becomes $J$, because the registry gives $n$ to the number of training examples. The source's search value `\nu_{t}` is written $\hat{\nu}_t$ here, with the hat that [[Notation]] gives to an estimate, so that it does not read as a variance.
- The source writes the strength of the $L_2$ penalty in Equation (1) as `c`; this note writes it $\lambda$, the wiki's symbol for the strength of a penalty.
- Equation (1) sums the three losses over the hypothetical steps $k = 0, \dots, K$ and adds the penalty once. In the board games, which have no intermediate rewards, the reward loss is left out, the value target is the outcome of the game and the value loss is a squared error; in Atari every target is first passed through an invertible scaling and written as a categorical distribution over $601$ supports between $-300$ and $300$, so the reward and value losses are cross-entropies and the policy loss is a cross-entropy there and in the board games (Equation (1) and its footnote, Appendix F, Appendix G).
- The search is an upper-confidence-bound Monte Carlo tree search of the kind [[AlphaZero]] uses, with its backup generalised to intermediate rewards, a discount factor different from $1$ and unbounded values: the value estimates are normalized by the minimum and maximum seen in the tree before they enter the rule that picks an action (Appendix B). Inside the search tree the model replaces the game rules in three places: the state transitions, the actions available and the terminal nodes, of which the search takes no special notice, the terminal states being treated as absorbing during training (Appendix A).
- The source says that the algorithm is built on AlphaZero's search and search-based policy iteration, and extends it to single-agent domains and intermediate rewards (Section 1); it does not say whether MuZero is on-policy or off-policy, so this note leaves that property empty: the actions are sampled from the visit counts of the search that the current parameters produce, while the model is fitted to the trajectories of earlier parameters held in a replay buffer (Sections 1 and 3, Appendix G).
- The experiments are the 57 games of the Arcade Learning Environment and the board games Go, chess and shogi, with `K = 5` hypothetical steps, 800 search simulations per move in the board games and 50 in Atari, and `n = 10` in Atari (Sections 3 and 4, Appendices C and G). Every game is played with discrete actions, the paper states no experiment on continuous actions, and the algorithm is designed for single-agent domains with discounted intermediate rewards of arbitrary magnitude (Sections 3 and 4, Appendix A).
- The dynamics function is deterministic and the extension to stochastic transitions is left to future work (Section 3). A variant, MuZero Reanalyze, re-runs the search on past time steps with the latest parameters and uses the refreshed policy as the target of 80% of the updates (Appendix H).
