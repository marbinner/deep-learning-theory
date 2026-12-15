---
type: paper
title: "RUDDER: Return Decomposition for Delayed Rewards"
authors: [Jose A. Arjona-Medina, Michael Gillhofer, Michael Widrich, Thomas Unterthiner, Johannes Brandstetter, Sepp Hochreiter]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1806.07857"
summary: Proposes RUDDER, which redistributes delayed rewards to the steps that cause them, and shows that temporal-difference updates propagate a delayed reward exponentially slowly while RUDDER learns several delayed tasks faster.
review: draft
---

## What it shows

- Argues that for delayed rewards, temporal-difference learning requires exponentially many updates to propagate the reward back, and Monte Carlo estimation can affect exponentially many states (Section 1).
- Proves in Theorem A8 that with a zero-initialised Q-table and a reward received only at the end of an episode, the Q-value of a state-action pair a given number of steps before the reward receives its first update no earlier than that episode, and eligibility traces decay the propagated reward by a geometric factor over the steps back (Appendix A3.3).
- Proposes reward redistribution to create return-equivalent decision processes with zero expected future reward, and return decomposition by contribution analysis with a recurrent network (Sections 2 and 3).
- Evaluates RUDDER on three artificial delayed-reward tasks and on 52 Atari games; on Trace-Back, where only the first two of 20 actions matter, it reports RUDDER significantly faster than temporal-difference and reward-shaping methods with p-values below 10 to the power -17 (Section 4, Figure 1(III)).

## Limits

- Theorem A8 concerns the propagation of a reward in a Q-table under a particular delayed-reward and zero-initialisation condition; it is not a sample-complexity lower bound for learning the optimal policy as a function of intervening decisions.
- The artificial tasks are tabular problems whose grid size and episode length grow with the delay in the long-delay comparisons; the paper reports empirical learning times for several delays but no theoretical bound on samples versus the number of irrelevant decisions.
- RUDDER's return decomposition fits a recurrent model to returns and redistributes the reward; its empirical gains do not separate the effect of the number of irrelevant decisions from other features of the tasks.
