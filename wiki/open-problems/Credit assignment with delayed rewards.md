---
type: open-problem
summary: How does the number of irrelevant decisions between an action and its reward affect the samples needed to learn which action mattered?
home: "[[Open problems]]"
prerequisites: ["[[Delayed reinforcement]]"]
status: open
review: draft
---

> [!open]
> When a reward that reveals which action mattered arrives after a run of later decisions that do not influence it, how does the number of those irrelevant decisions change the number of samples needed to learn which earlier action produced the reward?

Delayed reinforcement separates the action that causes an outcome from the reward that reveals it: a long horizon of subsequent decisions, none of which significantly influences the outcome, lies between the remote action and the delayed reward ([[pignatelli2023survey]], Section 5.1). Methods that assign credit by temporal recency then tend to reinforce decisions near the reward rather than the remote action. This page asks how the length of that intervening run of irrelevant decisions affects the samples needed to identify the action that mattered, and what the literature establishes about that dependence.

## The question

![[Delayed reinforcement]]

The question is about the number of irrelevant decisions between a remote action and its delayed outcome, not merely about elapsed time or about whether reward is sparse. It separates two variables that are often confounded: the total horizon or number of states, which can grow with a long causal chain of relevant actions, and the number of decisions inside the delay that have no influence on the outcome. The survey distinguishes delayed reinforcement from delayed effects caused by a long chain of required actions, and identifies ignoring the irrelevant decisions as the main challenge of the former ([[pignatelli2023survey]], Section 5.1).

No paper this page cites states this question as a formal conjecture. A precise statement would have to specify a model that isolates the number of irrelevant decisions from exploration, state size and stochasticity; the quantity that measures the samples needed, such as regret or sample complexity to identify the remote action; whether the delay length is known or random; and whether the lower bound in the number of irrelevant decisions matches the upper bound.

## What is known

Theorem A8 gives a propagation statement for temporal-difference updates under a delayed reward and zero initialization: for delayed rewards, temporal-difference updates require exponentially many updates to correct the bias, with the number of updates exponential in the delay steps ([[arjona2019rudder]], Appendix A3.3).

![[Temporal-difference updates propagate a delayed reward exponentially slowly]]

On a concrete task with many irrelevant decisions the same paper compares learning algorithms. Trace-Back has twenty decisions per episode, only the first two of which affect the delayed reward, and RUDDER learns it faster than temporal-difference and reward-shaping methods.

![[RUDDER is faster than temporal-difference and reward-shaping methods on Trace-Back]]

In a structured control problem the irrelevance of intervening decisions can be stated exactly. In a lost-sales inventory system with deterministic lead time, the rewards during the lead time are conditionally independent of the order given the state, so the lead time makes explicit which intervening rewards cannot carry information about the order.

![[Lead time makes intervening rewards conditionally independent of the order]]

Exploiting that structure in the policy gradient reduces variance, and the guaranteed reduction grows with lead time.

![[Shifting the return past the lead time reduces gradient variance quadratically in the effective delay]]

Empirically, exploiting the known lead-time structure in the same inventory family gives growing sample-efficiency gains as lead time grows.

![[Delay-aware policy gradients need fewer interactions as lead time grows]]

For MDPs with delayed, composite and partially anonymous rewards, a regret bound shows that the delay penalty can enter additively rather than multiplying the usual horizon dependence.

![[Delayed reward adds an additive term to the regret of an average-reward MDP]]

A parallel line of work studies a different delay: the whole feedback from an episode arrives later, while the decisions within the episode remain part of the feedback. In that model the regret also gains an additive term in the expected delay.

![[Delayed episode feedback adds an additive term in the expected delay to regret]]

## What a solution would have to show

1. **A model that isolates the number of irrelevant decisions.** It should vary the number of intervening decisions that do not influence the outcome while holding fixed the horizon's relevant causal chain, the state and action spaces, the reward scale, the stochasticity and the exploration mechanism. The inventory lemma gives such a statement for one structured model, but there the lead time also changes the dimension of the state and the number of rewards before arrival ([[amiri2026delay]], Section 5.2). The main Trace-Back task fixes the episode horizon at 20 steps and has only two relevant actions ([[arjona2019rudder]], Section 4), but the appendix varies the delay $n$ together with the grid size and episode length and reports learning times across several delays; it does not isolate the number of irrelevant decisions from the changing grid.

2. **An upper bound in that number.** A result should bound the samples or regret needed to identify the remote action as a function of the number of irrelevant decisions, ideally with an explicit dependence and a clear distinction between additive and multiplicative effects. The regret bounds above penalize a delay in reward spillover or feedback arrival additively ([[mondal2023delayed]], Theorem 1; [[howson2021optimism]], Theorem 2), while the guaranteed variance reduction grows with the effective lead-time block in a known inventory model ([[amiri2026delay]], Theorem 4.7).

3. **A matching lower bound.** To say that the number of irrelevant decisions makes credit assignment fundamentally harder, one needs a lower bound in that number, not only a slow mechanism of a particular algorithm. The exponential decay in the temporal-difference theorem is a property of those updates under zero initialization ([[arjona2019rudder]], Appendix A3.3), and the lower bound discussed for delayed rewards is linear in the reward-spillover bound rather than in a count of irrelevant decisions ([[mondal2023delayed]], Section 4). The delayed-feedback result has no matching lower bound in the expected delay ([[howson2021optimism]], Section 5).

4. **What is known about the delay.** A general answer should distinguish known deterministic delays from unknown or random delays. The inventory estimator uses the known deterministic lead time and the known balance equations ([[amiri2026delay]], Section 4), the delayed-reward regret algorithm requires the spillover bound as an input ([[mondal2023delayed]], Section 4.2), and the delayed-feedback analysis assumes i.i.d. delays with finite mean and does not require an upper bound on the delay ([[howson2021optimism]], Section 3).

5. **Separation from exploration and information sparsity.** An information-theoretic account argues that reward sparsity is not the true hardness measure and proposes information sparsity as a replacement ([[arumugam2021information]], Section 3).

## Approaches tried

**Reward redistribution and return decomposition.** [[arjona2019rudder]] observes that temporal-difference learning propagates a delayed reward slowly and Monte Carlo estimates can have high variance over many future paths, and proposes RUDDER: redistribute the delayed reward across the trajectory by return decomposition so that the expected future reward is zero, then estimate action-values from the redistributed immediate rewards. The paper proves the exponential propagation statement for temporal-difference updates and reports large empirical speedups on artificial delayed tasks and improved scores on Atari games.

**Structural credit assignment from known dynamics.** [[amiri2026delay]] reads the credit structure of inventory control directly from the balance equations. Lemma 4.1 shows that an order cannot affect costs before its deterministic lead time, and the paper turns this into the BEPG family of policy-gradient estimators, with variance guarantees and experiments showing growing gains with lead time.

**Regret minimization under delayed reward or feedback.** [[mondal2023delayed]] gives an optimistic algorithm for average-reward MDPs with delayed, composite and partially anonymous rewards, with an additive delay term in the regret bound; [[howson2021optimism]] gives active and lazy updating meta-algorithms for optimistic episodic model-based learners with delayed episode feedback and an additive term in the expected delay. These results show that delayed feedback need not multiply the leading regret in their models.

**Information-theoretic diagnosis of credit assignment.** [[arumugam2021information]] argues that reward sparsity does not explain the difficulty of credit assignment, since adding a constant to a reward removes sparsity without changing the optimal policy or the need for credit, and defines information sparsity through the information between actions and returns given states. This offers a diagnostic for whether a task gives the learner enough signal about which action mattered and a family of information-theoretic credit measures; it does not derive a sample-complexity result as a function of delay length or an algorithm with a regret bound. The survey likewise notes that diagnosing delayed effects has no agreed formal definition ([[pignatelli2023survey]], Section 5.1).
