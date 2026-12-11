---
type: definition
kind: procedure
family: rl-algorithm
aliases: [CQL]
summary: "An offline reinforcement learning algorithm that trains the action values with a penalty on the actions the dataset does not contain, so that the value of a policy under them is a lower bound on its true value."
axis: algorithm
source: "[[kumar2020conservative]]"
locator: "Sections 3.1 and 3.2, Equations 1 to 4"
approach: actor-critic
on-policy: false
value-function: true
action-space: [discrete, continuous]
review: draft
---

**Conservative Q-learning** (CQL) is an offline reinforcement learning algorithm: it trains an estimate of the action values of a policy from a fixed dataset of transitions, with no further interaction with the environment, and it adds to the Bellman error a penalty that pushes the action values of the actions the dataset does not contain down, so that the value of a policy under the learned action values lower-bounds its true value. Let $\mathcal{D}$ be the dataset of transitions $(s, a, r, s')$ collected under a behavior policy $\beta$, with $s$ a state, $a$ an action, $r$ the reward and $s'$ the next state, $\gamma$ the discount factor, $Q(s,a)$ the estimate of the action value of $a$ in $s$ under a policy $g$, $\hat{\mathcal{B}}$ the empirical Bellman backup of the policy on one sample of $\mathcal{D}$, $\mu$ a distribution over actions at the states of $\mathcal{D}$, $u$ the index of the update and $\alpha \ge 0$ the strength of the penalty. For its derivation the source assumes that the empirical behavior policy $\hat\beta$ puts positive probability on every action at every state of the dataset. The conservative update of Equation 1 is

$$Q_{u+1} = \arg\min_{Q} \; \alpha \, \mathbb{E}_{s \sim \mathcal{D}, \, a \sim \mu(a \mid s)} \bigl[ Q(s,a) \bigr] + \frac{1}{2} \, \mathbb{E}_{s, a, s' \sim \mathcal{D}} \left[ \left( Q(s,a) - \hat{\mathcal{B}} Q_u(s,a) \right)^2 \right] ,$$

whose first term is lowered by the penalty on the actions drawn from $\mu$. The update of Equation 2 adds to it the second expectation, subtracted:

$$Q_{u+1} = \arg\min_{Q} \; \alpha \left( \mathbb{E}_{s \sim \mathcal{D}, \, a \sim \mu(a \mid s)} \bigl[ Q(s,a) \bigr] - \mathbb{E}_{s \sim \mathcal{D}, \, a \sim \hat\beta(a \mid s)} \bigl[ Q(s,a) \bigr] \right) + \frac{1}{2} \, \mathbb{E}_{s, a, s' \sim \mathcal{D}} \left[ \left( Q(s,a) - \hat{\mathcal{B}} Q_u(s,a) \right)^2 \right] ,$$

so the first expectation is lowered by the penalty and the second raised. The source states two theorems on the bounds they give. For the update of Equation 1, in the tabular setting in which no function approximation is used, with bounded rewards, $|r(s,a)| \le R_{\max}$, Theorem 3.1 shows that, when $\mu$ has support inside that of the empirical behavior policy $\hat\beta$ and the penalty strength is large enough, the resulting action values lower-bound the true ones at every state of the dataset and at every action, with probability at least $1-\delta$, the probability being over the sampling error of the dataset: the empirical Bellman backup deviates from the exact one by at most a constant times the square root inverse of the counts of the dataset, and the theorem holds when that deviation is controlled; and with the exact Bellman operator in place of $\hat{\mathcal{B}}$, any positive strength suffices. For this update with $\mu = g$, in the same tabular setting and with bounded rewards, $|r(s,a)| \le R_{\max}$, Theorem 3.2 shows that, when the penalty strength is large enough, the expected value of the action values under $g$ lower-bounds the value of $g$ at every state of the dataset; and with the exact Bellman operator in place of $\hat{\mathcal{B}}$, any positive strength suffices. The update can be run as a [[Q-learning]] update, with the Bellman optimality backup in place of $\hat{\mathcal{B}}$, or as an actor-critic one, where a policy is improved towards the actions of highest action value. The source gives two instances of the family: the one whose regularizer is the entropy of the action distribution, whose penalty is then a soft-maximum of the action values, and the one whose regularizer is minus the KL divergence of the action distribution to a prior $\rho$ over actions, whose penalty is then an exponential weighted average of the action values when $\rho$ is the previous policy.

> [!notation]
> - $s$ — a state of the environment; $s'$ the state that follows it.
> - $a$ — an action taken in a state.
> - $r$ — the reward received for taking an action in a state.
> - $R_{\max}$ — the bound on the reward: $|r(s,a)| \le R_{\max}$ for every state and action.
> - $\beta$ — the behavior policy that collected the dataset $\mathcal{D}$: the policy its actions were drawn from. The source writes it `π_β`.
> - $\hat\beta$ — the empirical behavior policy: the observed frequency of each action at each state of $\mathcal{D}$. The source writes it `π̂_β`.
> - $\gamma$ — the discount factor of the return.
> - $Q$ — the action value: the expected return from taking an action in a state and following a policy after it.
> - $\hat{\mathcal{B}}$ — the empirical Bellman backup: the backup of the policy on one transition of $\mathcal{D}$.
> - $g$ — a policy: a rule that chooses an action at each state.
> - $\mu$ — a distribution over actions at the states of the dataset, whose expected action value the penalty lowers.
> - $\rho$ — a prior distribution over actions, the one the KL-divergence instance of the family takes its regularizer against.
> - $\mathcal{R}$ — the regularizer of the action distribution in the family of Equation 3, added to the penalty: the entropy of $\mu$ in one instance, minus the KL divergence of $\mu$ to $\rho$ in the other.
> - $\alpha$ — the strength of the penalty.
> - $u$ — the index of the update.
> - $\delta$ — the failure probability of the bounds of the source's Theorems 3.1 and 3.2: they hold with probability at least $1-\delta$.
> - $\varepsilon$ — the largest total-variation distance between the policy of the next iteration and the soft-optimal policy of the current action values that the analysis of Theorem 3.3 allows.

```quote
Our choice of penalty is to minimize the expected Q-value under a particular distribution of state-action pairs, $\mu(\mathbf{s},\mathbf{a})$. [...] Since standard Q-function training does not query the Q-function value at unobserved states, but queries the Q-function at unseen actions, we restrict $\mu$ to match the state-marginal in the dataset, such that $\mu(\mathbf{s},\mathbf{a})=d^{\pi_{\beta}}(\mathbf{s})\mu(\mathbf{a}|\mathbf{s})$. [...] Intuitively, since Equation 2 maximizes Q-values under the behavior policy $\hat{\pi}_{\beta}$, Q-values for actions that are likely under $\hat{\pi}_{\beta}$ might be overestimated, and hence $\hat{Q}^{\pi}$ may not lower-bound $Q^{\pi}$ pointwise. [...] CQL can be instantiated as either a Q-learning algorithm (with $\mathcal{B}^{*}$ instead of $\mathcal{B}^{\pi}$ in Equations 3, 4) or as an actor-critic algorithm.
```

## Remarks

- The source writes the policy as `π`, the behavior policy as `π_β` and the empirical behavior policy as `π̂_β`, with `π_β(a|s)` the probability of an action under it. This wiki writes the policy as $g$, the behavior policy as $\beta$ and the empirical behavior policy as $\hat\beta$, because $\pi$ is the wiki's circle constant, as [[Cost of a sequential policy]] does. The source writes the empirical Bellman backup as an operator with a hat and a superscript naming the policy; this note writes it as $\hat{\mathcal{B}}$, without the superscript.
- The state and the action are written $s$ and $a$ as in [[Cost of a sequential policy]], and the policy $g$ as there; this note adds the reward $r$, the next state $s'$ and the behavior policy $\beta$, which that note does not have.
- The penalty of the update is the difference of two expectations: one over the actions drawn from $\mu$ at the states of the dataset, which the penalty lowers, and one over the actions of the empirical behavior policy $\hat\beta$, which it raises. The source's Equation 1 keeps only the first; in the tabular setting in which no function approximation is used and with bounded rewards, its Theorem 3.1 states that, when $\mu$ has support inside that of $\hat\beta$ and the penalty strength is large enough, the resulting action values lower-bound the true ones at every state of the dataset and at every action, with probability at least $1-\delta$, and that with the exact Bellman operator in place of $\hat{\mathcal{B}}$ any positive strength suffices. Its Equation 2 adds the second; in the same tabular setting and with bounded rewards, its Theorem 3.2 states that with $\mu = g$ and the penalty strength large enough, or with the exact Bellman operator and any positive strength, the value of the policy under the resulting action values is a lower bound on the true value of the policy at every state of the dataset, a tighter bound than the pointwise one of Equation 1.
- The family of the source is written as Equation 3: the penalty of Equation 2 with the action distribution $\mu$ maximized over, plus a regularizer $\mathcal{R}(\mu)$ of $\mu$. One instance takes the regularizer to be the entropy of $\mu$, which gives a soft-maximum of the action values in the penalty; the other takes it to be minus the KL divergence of $\mu$ to the prior $\rho$, which gives an exponentially weighted average of the action values when $\rho$ is the previous policy.
- The paper's analysis assumes that the policy changes slowly: the total-variation distance between the policy of the next iteration and the soft-optimal policy of the current action values is at most $\varepsilon$ (Theorem 3.3), but the algorithm adds no KL penalty, clipping or constraint to the policy update — its Algorithm 1 uses SAC-style entropy regularization, and the paper says that CQL methods do not use a policy constraint — so the property `trust-region` is left empty. `baseline` and `world-model` are left empty for the same reason: the source subtracts nothing from the action value to reduce the variance of the update, and it learns no model of the environment, but it states neither in words.
- `on-policy` is false: the dataset $\mathcal{D}$ is collected once, under the behavior policy $\beta$, and the agent takes no further action in the environment.
