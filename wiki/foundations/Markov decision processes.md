---
type: foundation
summary: "States, actions, rewards and the Bellman equations: the setting of reinforcement learning."
home:
  - "[[Foundations]]"
  - "[[Reinforcement learning]]"
prerequisites: []
review: draft
---

> [!claim]
> A Markov decision process is a finite set of states, a finite set of actions, a transition kernel, a bounded reward and a discount factor; its value functions are the unique fixed points of the Bellman operators, which are $\gamma$-contractions, and an optimal policy is deterministic, stationary and greedy with respect to the optimal action values.

The reinforcement-learning statements of this wiki are stated for Markov decision processes and the value functions on them. This page fixes the setting and the two facts the rest of the wiki uses: that the value of a policy and the optimal value are the unique fixed points of contraction operators, and that an optimal policy exists among the deterministic stationary ones. It follows the survey of [[belomestny2026mathematical]], whose Chapter 3 states the dynamic programming the reinforcement learning chapters of this wiki build on, and the definition already in the wiki, [[Discounted Markov decision process]].

The page is about the setting, not about the algorithms: [[Q-learning]], [[Pessimistic value iteration]] and the rest are procedures that estimate these objects from data, and what they can estimate is the subject of the pages they have of their own.

## Definition

A **discounted Markov decision process** is a tuple $M=(\mathcal{S},\mathcal{A},P,r,\gamma,\mu_0)$ with finite state space $\mathcal{S}$, finite action space $\mathcal{A}$, transition kernel $P(s'\mid s,a)$, reward function $r(s,a)\in[0,r_{\max}]$, discount factor $\gamma\in[0,1)$ and initial state distribution $\mu_0$. A policy $g$ maps each state to a distribution over actions; its value function $V^g$ and action-value function $Q^g$ are the expected discounted returns from a state and from a state-action pair under $g$. The value iteration iterates of the results below are written $V_k$ with a subscript, to tell them from the value functions with a superscript.

![[Discounted Markov decision process]]

The Markov property is in the kernel: the next state depends on the past only through the current state and action, $s_{t+1}\sim P(\cdot\mid s_t,a_t)$. The policy class matters as much as the kernel. Policies that read the whole history of the run are more general, but they buy nothing here:

![[Optimal deterministic stationary policy]]

So the search for an optimal policy is a search over maps from states to actions, and when the state space is discrete and the action space finite an optimal policy can be taken deterministic and greedy with respect to the optimal action values. The reward is bounded, $r(s,a)\in[0,r_{\max}]$, so every value function lies in $[0,V_{\max}]$ with $V_{\max}=r_{\max}/(1-\gamma)$: the geometric series of discounted rewards converges, and the bound is uniform over policies.

Two restrictions of the setting appear as conditions of their own when a result needs them: [[Finite Markov decision process]] for the finiteness and reachability, and [[Deterministic Markov decision process transitions]] when the kernel itself is deterministic. The data conditions — what the learner gets to observe — are separate: [[Independent batch of transitions]] for a fixed batch, [[Generative model for a discounted Markov decision process]] for sampling access to the kernel.

## Facts used in this wiki

> [!notation]
> - $\varepsilon$ — the accuracy tolerance: the suboptimality of a policy in the sample-complexity bounds below, and the accuracy of an action-value function near $Q^\star$ in the contraction result above; both are the same kind of tolerance, an error bound in the value scale.
> - $\alpha_t$ — the step size of the stochastic-approximation update of Q-learning at time $t$, in $[0,1]$ with $\sum_t \alpha_t = \infty$ and $\sum_t \alpha_t^2 < \infty$; the source writes it `\alpha_{t}`.

**The values are fixed points of contractions.** The Bellman policy operator of a policy $g$ and the Bellman optimality operator map value functions to value functions, and both are $\gamma$-contractions in the supremum norm. This is the whole of dynamic programming: the value of a policy is the unique fixed point of its operator, the optimal value the unique fixed point of the optimality operator, and iterating the operator converges to it at the geometric rate $\gamma^k$.

![[The Bellman operators are gamma-contractions and their fixed points are unique]]

Every value-based algorithm in this wiki estimates these fixed points from data: [[Fitted Q-iteration]] applies the empirical Bellman operator to a batch, [[Pessimistic value iteration]] applies it with a penalty, and the convergence claims of those pages rest on the contraction above. The rate $\gamma^k/(1-\gamma)$ is the worst case over initializations in the value range, and as the discount factor gets closer to $1$ value iteration gets too slow, which is why accelerated schemes exist (Section 3.4 of the survey). The sample complexities the survey collects carry their own dependence on the effective horizon: $\tilde O\bigl(S|\mathcal{A}|(1-\gamma)^{-4}\varepsilon^{-2}\bigr)$ for Q-learning, whose dependence on the effective horizon it calls suboptimal compared to model-based planning, and $\tilde O\bigl(S|\mathcal{A}|(1-\gamma)^{-3}\varepsilon^{-2}\bigr)$ for a generative model.

**A planner on the empirical MDP is as good as any planner can be.** Under a generative model, the empirical MDP $\widehat{M}$ of the samples can be handed to any planner, and a policy optimal in $\widehat{M}$ is near-optimal in $M$ at a sample size that is minimax optimal up to a logarithmic factor.

![[Plugging an empirical MDP into a planner is minimax optimal]]

The source draws the consequence itself: the optimality of the model-based result "allows the use of any efficient planning algorithm in the empirical MDP, which simplifies algorithm design due to that the algorithm utilized need not be tied to the sampling procedure". The abstract calls the setting "a natural abstraction which permits the investigation of sample-based planning over a long horizon, decoupled from the complexity of exploration"; the generative model hands over every state-action pair asked for, which a single trajectory does not, and exploration is what the bandit and exploration pages of this wiki are about.

## Where it is used

- [[Fitted Q-iteration]], [[Pessimistic value iteration]] and [[Value iteration with lower confidence bound]] are procedures that estimate the fixed points of the Bellman operators from a batch; their guarantees assume the discounted MDP and the contraction behind it.
- [[Bellman completeness]] and [[Value-function realizability]] are conditions on the class of value functions that the Bellman operator acts on, and the sample complexity results of offline reinforcement learning are stated under them.
- [[Linear MDP]] is the setting in which the transition kernel and the reward are linear in a known feature map, and the results on pessimistic value iteration there assume it.
- [[Q-learning]] and [[Retrace]] are algorithms whose updates are stochastic approximations of the Bellman operators. Their convergence is not the contraction of this page alone: the survey's proof of Q-learning convergence contracts the update matrices $I-\alpha_t(I-\gamma P^{\pi^\star})$ and applies a martingale contraction lemma with a concentration inequality for the noise (Section 4.2), and the Retrace paper ([[munos2016safe]]) proves its own operator a $\gamma$-contraction (Theorem 1) and the almost-sure convergence of its online update by a stochastic-approximation argument (Theorems 2–3). The Bellman contraction is the deterministic part of these arguments, not the whole.
- [[Multi-armed bandits]] is the special case of the episodic Markov decision process with $H=1$ and a single state, which the survey calls just an instance of the stochastic bandit problem.