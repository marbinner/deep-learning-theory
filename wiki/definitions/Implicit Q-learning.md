---
type: definition
kind: procedure
family: rl-algorithm
aliases: [IQL]
summary: "An offline reinforcement learning algorithm that fits the state value to an upper expectile of the action values of the dataset actions, backs that value up into the action values, and extracts the policy by advantage-weighted regression."
axis: algorithm
source: "[[kostrikov2021offline]]"
locator: "Sections 4.1 to 4.3, Equations 5 to 7"
approach: value-based
on-policy: false
value-function: true
world-model: false
action-space: [discrete, continuous]
review: draft
---

**Implicit Q-learning** (IQL) is an offline reinforcement learning algorithm: it learns action values from a fixed dataset $\mathcal{D}$ of transitions $(s,a,r,s')$, with no further interaction with the environment, and it never evaluates the action values at an action the dataset does not contain. It does so by fitting a state value to an upper expectile of the action values of the dataset actions at its state, and backing that value up into the action values. With $s$ a state, $a$ an action, $s'$ the state that follows, $r$ the reward, $\gamma$ the discount factor, $Q(s,a)$ the action value, $V(s)$ the state value, $\tau \in (0,1)$ the expectile level and $\rho_\tau$ the asymmetric squared loss of expectile regression, the algorithm alternates between the two objectives of Equations 5 and 6,

$$\rho_V=\mathbb{E}_{(s,a)\sim\mathcal{D}}\left[\rho_\tau\bigl(Q(s,a)-V(s)\bigr)\right],$$

$$\rho_Q=\mathbb{E}_{(s,a,s')\sim\mathcal{D}}\left[\bigl(r(s,a)+\gamma V(s')-Q(s,a)\bigr)^2\right],$$

each fitted on its own networks, the action-value target a copy of the action values that follows by interpolation with parameter $\alpha$, which the source calls soft updates defined via Polyak averaging, and then extracts the policy by [[Advantage-weighted regression]]: a likelihood regression on the dataset actions with weights the exponentiated advantage over an inverse temperature $\beta_{\mathrm{AWR}}$,

$$\rho_\pi=\mathbb{E}_{(s,a)\sim\mathcal{D}}\left[\exp\bigl(\beta_{\mathrm{AWR}}\,(Q(s,a)-V(s))\bigr)\log g(a\mid s)\right],$$

with $g$ the policy. The asymmetric loss is $\rho_\tau(u)=|\tau-\mathbf{1}\{u<0\}|\,u^2$: for $\tau>0.5$ it weighs the values below $V(s)$ less and those above more, so that $V(s)$ approaches the largest action values of the dataset actions at $s$ as $\tau$ grows towards 1, and equals their mean at $\tau=0.5$, where the value learning is [[SARSA]]-style evaluation. The source's Theorem 3 states that, with $V_\tau$ the ideal solution of the value objective of level $\tau$ and $Q^\star$ the optimal action value constrained to the support of the behavior policy $\beta$ of the dataset, $V_\tau(s)$ converges to $\max_{a:\,\beta(a\mid s)>0} Q^\star(s,a)$ as $\tau \to 1$ (the convergence rests on Lemma 1, which takes a random variable of bounded support); the source presents this as showing that its method approximates the optimal state-action value under the dataset support constraints and performs multi-step dynamic programming, while neither loss queries the action values at an action outside $\mathcal{D}$ and no policy influences them. Both steps take the minimum of two action-value networks, for the $V$-function and policy updates, as clipped double Q-learning does.

> [!notation]
> - $s$ — a state of the environment; $s'$ the state that follows it.
> - $a$ — an action taken in a state.
> - $r$ — the reward received for taking an action in a state.
> - $\gamma$ — the discount factor of the return.
> - $Q$ — the action value: the expected discounted return from taking an action in a state and then following a policy.
> - $V_\tau$ — the ideal solution of the value objective at expectile level $\tau$, defined recursively in terms of $Q_\tau$, the ideal solution of the action-value objective: the source's Theorem 3 is about it.
> - $\tau$ — the expectile level: the level of the upper expectile of the action values that the state value is fitted to, a hyperparameter between 0 and 1.
> - $\rho_\tau$ — the asymmetric squared loss of expectile regression: $\rho_\tau(u)=|\tau-\mathbf{1}\{u<0\}|\,u^2$, for a value $u$ of the argument.
> - $u$ — the argument of the loss $\rho_\tau$: the difference between a target value and the value fitted to it.
> - $\beta$ — the behavior policy that collected the dataset $\mathcal{D}$; $\beta(a \mid s)>0$ says that $a$ is among the actions the dataset can contain at $s$.
> - $Q^\star$ — the optimal action value constrained to the support of $\beta$.
> - $g$ — the policy: the rule that chooses an action at each state.
> - $\alpha$ — the parameter of the soft update of the target action values towards the learned ones: the target follows by interpolation with $\alpha$.
> - $\beta_{\mathrm{AWR}}$ — the inverse temperature of the advantage-weighted regression that extracts the policy; the source writes it `β`, which this note reserves for the behavior policy.

```quote
[...] Instead of estimating expectiles just with respect to the actions in the support of the data, it also incorporates stochasticity that comes from the environment dynamics [...] Therefore, a large target value might not necessarily reflect the existence of a single action that achieves that value, but rather a "lucky" sample that happened to have transitioned into a good state. We resolve this by introducing a separate value function that approximates an expectile only with respect to the action distribution, leading to the following loss: [...] Note that these losses do not use any explicit policy, and only utilize actions from the dataset for both objectives, similarly to SARSA-style policy evaluation. [...] In the spirit of preserving simplicity and efficiency, we aim for a simple method for policy extraction. As before, we aim to avoid using out-of-samples actions. Therefore, we extract the policy using advantage weighted regression
```

## Remarks

- The source writes the dataset $\mathcal{D}$, the action values `Q_θ` and its target copy `Q_θ̂`, and the state value `V_ψ`; this note writes the two networks without their parameters, $Q$ and $V$. It writes the policy as `π_φ`; this note writes it $g$, because `π` is the wiki's circle constant, as [[Conservative Q-learning]] does. It writes the inverse temperature of the policy extraction as `β`; this note writes it $\beta_{\mathrm{AWR}}$ and reserves `β` for the behavior policy, which the source writes `π_β`. The asymmetric loss the source writes `L_2^τ` this note writes $\rho_\tau$, because $\ell$ is the wiki's loss on one example and $L$ its depth. The events the source marks with `𝟙` this note marks with $\mathbf{1}\{\cdot\}$, as the wiki writes the indicator.
- `approach: value-based` records what the source says of the algorithm: it learns the state and action values by temporal-difference backups and extracts the policy from them afterwards, with no policy that influences the values during training (Sections 4.2 and 4.3).
- `on-policy: false` records that the dataset is collected once under a behavior policy $\beta$ and the agent takes no further action in the environment (Section 3). `world-model: false` records that the source learns no model of the environment: the update of the action values backs the state value up through the transitions of the dataset.
- `trust-region` and `baseline` are left empty. The value training applies neither a constraint nor a regularizer, and the source says the policy extraction does apply an implicit constraint, in the spirit of prior work on advantage-weighted regression (Sections 1 and 2); the constraint belongs to that step and to [[Advantage-weighted regression]], whose `trust-region` property records it, not to a step of the algorithm that the property would name. The value loss subtracts nothing from the action value to reduce variance, but the source states neither a baseline nor its absence, so the property is left empty rather than set to `none`.
- `action-space: [discrete, continuous]` records the two spaces the source's experiments run in: the MuJoCo locomotion, Ant Maze, Kitchen and Adroit tasks of Section 5 have continuous actions, and the toy maze of Section 5.1 has a finite set of actions, which the source says the agent takes as commanded with probability 0.75 and moves to a random state with probability 0.25.
- The source places the algorithm between SARSA and Q-learning: it says its value learning defines the entire spectrum of methods between SARSA ($\tau=0.5$) and Q-learning ($\tau\to 1$) (Section 4.4), and the Q-learning side of that spectrum is the constrained maximum of Equation 4, over the actions the behavior policy supports, which expectile regression estimates; at $\tau=0.5$ the value learning is the SARSA-style evaluation of Equation 2. It compares with [[Batch-constrained Q-learning]] in Appendix D: its batch-constrained objective is similar to BCQ's, both taking the maximum over the actions the dataset support allows; BCQ implements that constraint by fitting a generative model, sampling candidate actions from it and taking the maximum over them, while IQL estimates expectiles and needs no density model, and the number of sampled actions of BCQ has similar properties to choosing the expectile level $\tau$.
- The optimality results are about the ideal solutions of Equations 5 and 6 and the limit $\tau \to 1$ (Theorem 3, with Lemma 1 for a random variable of bounded support and Corollary 2.1); no finite-sample bound and no result for neural-network function approximation is given, and $\tau$ is treated as a hyperparameter because a larger value approximates the maximum better but is harder to optimize (Section 4.4).
- In the experiments the source uses $\tau=0.9$ and inverse temperature 10.0 on the Ant Maze tasks, $\tau=0.7$ and inverse temperature 3.0 on the MuJoCo locomotion tasks, and $\tau=0.7$ with inverse temperature 0.5 and dropout 0.1 on the Kitchen and Adroit tasks (Appendix B); the networks are two hidden layers of 256 units with ReLU activations, trained with Adam at learning rate $3\cdot 10^{-4}$, with soft target updates of parameter 0.005 and the exponentiated advantages clipped to $(-\infty, 100]$.
