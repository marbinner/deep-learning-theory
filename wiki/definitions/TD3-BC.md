---
type: definition
kind: procedure
family: rl-algorithm
aliases: [TD3+BC]
summary: "TD3 with a behaviour cloning term added to its policy update: the actor maximizes a scalar-weighted action value minus the squared error to the dataset action, a minimalist offline reinforcement learning algorithm."
axis: algorithm
source: "[[fujimoto2021minimalist]]"
locator: "Section 5, Equations 3 to 5"
variant-of: "[[Twin delayed DDPG]]"
approach: actor-critic
on-policy: false
value-function: true
world-model: false
trust-region: none
action-space: continuous
built-from: ["[[Behavior cloning]]"]
review: draft
---

**TD3+BC** is an offline reinforcement learning algorithm: it learns from a fixed dataset of transitions, with no further interaction with the environment, by changing the policy update of [[Twin delayed DDPG|TD3]] in one place. Where the actor of TD3 maximizes the action value of its own action under the states of the dataset,

$$g = \arg\max_{g} \, \mathbb{E}_{(s,a)\sim\mathcal{M}}\bigl[Q(s,g(s))\bigr],$$

the actor of TD3+BC maximizes the action value, weighted by a scalar $\varpi$, minus the squared error to the dataset action, a [[Behavior cloning|behaviour cloning]] term:

$$g = \arg\max_{g} \, \mathbb{E}_{(s,a)\sim\mathcal{M}}\bigl[\varpi\, Q(s,g(s)) - \bigl(g(s)-a\bigr)^{2}\bigr].$$

The weight $\varpi$ is a hyperparameter that the source normalizes by scale: with $N$ transitions $(s_i,a_i)$ drawn from the dataset $\mathcal{M}$, it is a constant $\alpha$ divided by the mean of the absolute value of the action values,

$$\varpi = \frac{\alpha}{\frac{1}{N}\sum_{(s_i,a_i)}\bigl|Q(s_i,a_i)\bigr|},$$

the source estimating the mean over minibatches and having tuned only $\alpha$, which is $2.5$ in its experiments. The critics, their targets and the rest of the algorithm are TD3's, unmodified; the only other change to the algorithm is that every feature of every state of the dataset is normalized to mean $0$ and standard deviation $1$ before use.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $\mathcal{M}$ — the fixed dataset of transitions $(s, a)$ the algorithm learns from, collected under a behaviour policy; the source draws its state-action pairs from it, so the expectation of the policy update is over the dataset rather than over states visited by the current policy. The source writes it `𝒟`.
> - $g$ — the deterministic policy of the actor: a function from a state to an action. The source writes it `π`.
> - $Q$ — the action value: the expected discounted return after an action in a state and then following the policy; the critics are the twin critics of TD3.
> - $\varpi$ — the weight of the action value in the policy update, set by the normalization above. The source writes it `λ`.
> - $\alpha$ — the constant that sets the balance between value maximization and imitation: the larger it is, the more the update follows the action values and the smaller the weight on behaviour cloning. The source writes it `α`.
> - $N$ — the number of transitions $(s_i, a_i)$ in the dataset. The source writes it `N`.

```quote
We now describe such an approach to offline RL. Our algorithm builds on top of TD3 (Fujimoto et al., 2018), making only two straightforward changes. [...] This completes the description of TD3+BC. The Equations 3, 4, and 5 summarizes the entirety of our changes to TD3, and can be implemented by modifying only a handful of lines in most codebases.
```

## Remarks

- The source names the algorithm TD3+BC; the catalogue entry is named TD3-BC after the plan of the hub [[Reinforcement learning]], and the paper's name is kept as an alias.
- The source writes the policy as `π`, the dataset as `𝒟` and the weight of the action value as `λ`; this note writes them $g$, $\mathcal{M}$ and $\varpi$, because the registry fixes $\pi$ as the wiki's circle constant and $\mathcal{D}$ as the distribution of the data. The source states the policy update of TD3 itself, Equation 1, whose expectation runs over pairs of the dataset but whose action inside the action value is the policy's own; the update of TD3+BC, Equation 3, keeps that action value, weighted, and adds the behaviour cloning term $-(g(s)-a)^2$, in which the dataset action $a$ appears.
- The properties `value-function: true` and `world-model: false` record what the algorithm keeps from TD3 and what it adds nothing to: the twin critics of TD3 are trained unchanged, and no model of the environment is learned anywhere. `trust-region` is `none`, as in [[Twin delayed DDPG]]: the behaviour cloning term keeps the policy close to the actions of the dataset, but it is a penalty on the objective, not a bound on a step of the policy, and the source adds no KL penalty, clipping or constraint. `baseline` is left empty: the source subtracts nothing from the return to reduce variance, and states nothing about it either way.
- `on-policy` is false: the dataset is collected once, under a behaviour policy, and the agent takes no further action in the environment (Sections 1 and 3).
- The implementation of the source uses the author-provided implementation of TD3 with the default hyperparameters of its GitHub: [[Adam]] with learning rate $3\times 10^{-4}$ for the critic and the actor, a minibatch of $256$ transitions, a discount factor of $0.99$, target networks updated at a rate of $5\times 10^{-3}$, Gaussian policy noise of standard deviation $0.2$ clipped to $(-0.5, 0.5)$, a policy update every $2$ critic updates, and two hidden layers of $256$ units with ReLU for both networks (Appendix B, Table 4). Only $\alpha$ was tuned, over the range $\{1, 2, 2.5, 3, 4\}$, on Hopper-medium-v0 and Hopper-expert-v0 on a single seed (Appendix B).
