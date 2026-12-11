---
type: definition
kind: procedure
family: rl-algorithm
aliases: [BCQ, BCQL]
summary: "An off-policy Q-learning algorithm for a fixed batch of transitions whose value target takes the maximum only over actions that a generative model of the batch proposes, each moved by a bounded perturbation."
axis: algorithm
source: "[[fujimoto2019offpolicy]]"
locator: "Section 4.1, Equation 10, and Section 4.2, Equations 11 to 13"
approach: value-based
on-policy: false
value-function: true
action-space: continuous
built-from: "[[Q-learning]]"
review: draft
---

**Batch-constrained Q-learning** is an off-policy algorithm that learns action values from a fixed batch of transitions, with no further interaction with the environment: it is [[Q-learning]] whose value target takes the maximum over only those actions that the batch contains at the next state. Its tabular form, which the source calls BCQL, therefore takes the maximum in the target over the actions of the batch alone; its deep form for continuous actions, Batch-Constrained deep Q-learning (BCQ), replaces that set of actions by the actions that a state-conditioned variational auto-encoder of the batch proposes, each moved by a bounded perturbation. Let $\mathcal{D}$ be the fixed batch of transitions $(s,a,r,s')$, with $s$ a state, $a$ an action, $r$ the reward, $s'$ the state that follows, $\gamma$ the discount factor, $\eta$ the learning rate and $Q$ the action value. The tabular update is

$$Q(s,a) \leftarrow (1-\eta)\, Q(s,a) + \eta \left( r + \gamma \max_{a' \,:\, (s',a') \in \mathcal{D}} Q(s',a') \right),$$

where the maximum is over the actions $a'$ that occur with the next state $s'$ in the batch. BCQ replaces that maximum by one over $k$ actions sampled from a state-conditioned variational auto-encoder $G_\omega$ of the actions of the batch, each moved by at most $\Phi$ by a perturbation model $\xi_\psi$:

$$g(s) = \arg\max_{a_i + \xi_\psi(s,a_i,\Phi)} Q\bigl(s,\, a_i + \xi_\psi(s,a_i,\Phi)\bigr), \qquad \{a_i \sim G_\omega(s)\}_{i=1}^{k},$$

with $g$ the policy, $\omega$ the parameters of the generative model, $\psi$ those of the perturbation model and $\Phi$ the largest perturbation. It trains two Q-networks and forms the value target of both from a convex combination of their minimum and their maximum that puts the larger weight on the minimum.

> [!notation]
> - $s$ — a state of the environment; $s'$ the state that follows it.
> - $a$ — an action taken in a state; $a'$ another action at the next state.
> - $r$ — the reward received for taking an action in a state and arriving at the next state.
> - $\gamma$ — the discount factor of the return.
> - $Q$ — the action value: the expected return from taking an action in a state and then following a policy.
> - $g$ — the policy: the rule that chooses an action at each state.
> - $G_\omega$ — the state-conditioned variational auto-encoder that models the actions of the batch.
> - $\omega$ — the parameters of the generative model $G_\omega$.
> - $\xi_\psi$ — the perturbation model, which moves a sampled action by an amount in $[-\Phi,\Phi]$.
> - $\psi$ — the parameters of the perturbation model $\xi_\psi$.
> - $\Phi$ — the largest perturbation that the perturbation model may apply.

```quote
Batch-constrained policies can be used in conjunction with Q-learning to form batch-constrained Q-learning (BCQL), which follows the standard tabular Q-learning update while constraining the possible actions with respect to the batch:

$$Q(s,a)\leftarrow(1-\alpha)Q(s,a)+\alpha(r+\gamma\max_{a^{\prime}\text{s.t.}(s^{\prime},a^{\prime})\in\mathcal{B}}Q(s^{\prime},a^{\prime})).$$

[...] We introduce our approach to off-policy batch reinforcement learning, Batch-Constrained deep Q-learning (BCQ). BCQ approaches the notion of batch-constrained through a generative model. For a given state, BCQ generates plausible candidate actions with high similarity to the batch, and then selects the highest valued action through a learned Q-network. Furthermore, we bias this value estimate to penalize rare, or unseen, states through a modification to Clipped Double Q-learning (Fujimoto et al., 2018). As a result, BCQ learns a policy with a similar state-action visitation to the data in the batch, as inspired by the theoretical benefits of its tabular counterpart.
```

## Remarks

- The source writes the batch as `\mathcal{B}`, which this wiki uses for the squared bias of a risk, so this note writes it $\mathcal{D}$, as [[Conservative Q-learning]] does. It writes the policy as `π`, which is the wiki's circle constant, so this note writes it $g$; the learning rate as `α`, which this note writes $\eta$; the number of sampled actions as `n`, which this note writes $k$ because $n$ is the number of training examples; the parameters of the generative model as `ω` and those of the perturbation model as `φ`, which this note writes $\psi$ because $\varphi$ is the activation.
- The theorems of the source are about the tabular form: for a deterministic Markov decision process the tabular extrapolation error vanishes for exactly the batch-constrained policies (Theorem 2), and a coherent batch, one in which every transition ends in a state the batch contains unless that state is terminal, guarantees that such a policy exists when the start state is in the batch; and, given the Robbins-Monro stochastic convergence conditions on the learning rate and the standard sampling requirements on the batch, BCQL converges to the optimal batch-constrained policy, which the source says is guaranteed to outperform any behavioral policy from every state contained in the batch (Theorem 4). The source proves no such guarantee for BCQ.
- The source presents BCQ for continuous action spaces, as the first continuous-control deep reinforcement learning algorithm that learns from arbitrary, fixed batch data, and its theorems are for finite Markov decision processes; it presents no discrete-action version of BCQ. The property `action-space` therefore names continuous only.
- The source gives BCQ no model of the environment, no return baseline and no bound on a step of a policy, so `world-model`, `trust-region` and `baseline` are left empty. It mentions trust-region methods only as related work, and says that BCQ can be thought of as an off-policy variant of them, with the policy kept close, in output space, to the policies that collected the data; the constraint of BCQ itself is on the distance of the chosen actions to the data of the batch. `variant-of` is left empty too, because BCQ is not a change to an algorithm of the same family but a new one, built from [[Q-learning]].
- In the experiments of the source, BCQ is the only method that matches or outperforms the behavioral policy in all four batch tasks in MuJoCo environments, and its value estimates stay stable where those of [[Deep deterministic policy gradient|DDPG]] and [[Deep Q-network|DQN]] diverge; on the imitation task behavioral cloning performs best (Section 5, Figures 2 and 3).
