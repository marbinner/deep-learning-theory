---
type: paper
aliases: ["Watkins and Dayan 1992"]
title: "Q-learning."
authors: ["Christopher J. C. H. Watkins", "Peter Dayan"]
year: 1992
venue: "Machine Learning, 8, 279-292"
doi: 10.1007/BF00992698
summary: "Presents Q-learning, a model-free method of dynamic programming that estimates optimal action values from experience, and proves that it converges with probability 1 under conditions on the rewards, the learning rates and the sampling."
review: draft
---

## What it shows

- **Q-learning is model-free reinforcement learning, and a form of asynchronous dynamic programming** (Section 1): an agent learns to act optimally in a Markovian domain by experiencing the consequences of its actions, without building a map of the domain. The paper describes learning as proceeding similarly to Sutton's method of temporal differences: the agent tries an action at a state and evaluates its consequences by the immediate reward and its estimate of the value of the state it is taken to.
- **The Q values are defined, and the object is to estimate them for an optimal policy** (Section 2): the Q value of an action at a state is the expected discounted reward for executing the action there and following a policy thereafter, and an optimal policy takes an action that attains the maximum of the optimal Q values at each state.
- **The update moves the estimate with a learning factor** (Section 2, Equation 1): after the agent observes the next state and the reward, it adjusts its Q values using a learning factor, towards the reward plus the discounted best action value that it thinks it can do from the next state (Equation 2). The description assumes that the Q values are held in a lookup table, one entry for each state and action.
- **The convergence theorem** (Section 2, Theorem; proved in Section 3 and the appendix): with bounded rewards, learning rates between 0 and 1 for each state and action whose sum diverges and whose squares sum to a finite value, and a sequence of episodes that tries every action in every state infinitely often, the estimates converge to the optimal action values with probability 1. The proof is by an artificial controlled Markov process, the action-replay process, built from the episode sequence and the learning rates.
- **Two extensions are sketched** (Section 4): to the non-discounted case with absorbing goal states, and to the case where many Q values are changed in each iteration rather than one.

## Limits

- The theorem is proved for a lookup-table representation of the Q values; the paper says that Watkins (1989) shows Q-learning may not converge correctly for other representations (Section 2).
- The paper states that the theorem does not extend trivially to updates that use rewards from more than one earlier iteration, such as TD(`λ`), and that other proof methods may be required (Section 4).
- The theorem's condition that every action be tried in every state infinitely often is, in the paper's words, a strong condition on the way states and actions are selected (Section 2). The paper proves convergence and reports no experiments.
