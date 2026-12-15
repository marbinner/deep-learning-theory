---
type: paper
title: "Information-Theoretic Considerations in Batch Reinforcement Learning"
authors: ["Jinglin Chen", "Nan Jiang"]
year: 2019
venue: "International Conference on Machine Learning (ICML 2019)"
arxiv: "1905.00360"
summary: "Shows batch value-function approximation needs concentratability and Bellman completeness, gives sample bounds for FQI and a minimax variant, and proves a lower bound without coverage."
review: draft
---

> [!notation]
> - $\delta$ — the failure probability.
> - $\varepsilon$ — the suboptimality tolerance.
> - $V_{\max}$ — the upper bound on the value functions.
> - $C$ — the concentratability coefficient of the data distribution.
> - $\gamma$ — the discount factor.
> - $\mathcal{G}$ — the auxiliary class of Bellman backups.
> - $\mathcal{Q}$ — the class of candidate action-value functions.

## What it shows

- States the batch value-function approximation setting: a dataset of i.i.d. state-action transitions and a finite function class, with fitted Q-iteration (FQI) as the representative algorithm and a minimax Bellman-error variant as a more stable alternative (Section 2.2 and Section 3.1, Equations 2 and 6).
- Introduces three conditions: a concentratability coefficient bounding every admissible state-action distribution by a multiple of the data distribution (Assumption 1), realizability of the optimal action-value function in the value class (Assumption 2), and completeness of the class under the Bellman operator (Assumption 3).
- Theorem 2 gives a finite-sample bound for FQI under completeness of the value class and concentratability: with probability at least $1-\delta$, the output policy is $\varepsilon V_{\max}$-optimal once the sample size is $O(C\log(|\mathcal{F}|/\delta)/(\varepsilon^2(1-\gamma)^4))$.
- Theorem 3 gives the same kind of bound for the minimax Bellman-error algorithm when the value and auxiliary classes satisfy realizability and completeness, with $O(C\log(\lvert\mathcal{F}\rvert\lvert\mathcal{G}\rvert/\delta)/(\varepsilon^2(1-\gamma)^4))$ samples.
- Theorem 4 constructs a family of MDPs whose value and Bellman-backup classes satisfy realizability and completeness, yet no batch algorithm can have polynomial sample complexity uniformly over the family and over data distributions: without a constraint on induced state occupancies, even favorable data do not suffice.
- Corollary 6 shows that batch model-based reinforcement learning needs only realizability of a model class and concentratability: an information-theoretic algorithm taking the model class as input obtains the same sample complexity, because the value and Bellman-backup classes built from the model class inherit completeness for free.
- Proposition 9 identifies Bellman completeness for piecewise-constant value classes with bisimulation of the underlying state abstraction.
- Leaves as Conjecture 8 the existence of a value-profile family on which realizability alone fails to give polynomial sample complexity, after showing that two standard ways of building lower bounds cannot establish it (Section 5.1, Proposition 7).

## Limits

- The main sample-complexity corollaries are stated for finite value and auxiliary classes and infinite-iteration limits; approximate completeness and finite iteration are treated by more general bounds in Appendices C and D.
- The lower bound of Theorem 4 is about uniform sample complexity when no restriction is put on MDP dynamics or induced occupancies; the paper does not prove that completeness itself is necessary for value-based methods, and states that question as Conjecture 8.
- The model-based corollary is information-theoretic: it proves the existence of an algorithm that uses the model class, not a practical optimization procedure for it.
- The paper's illustrative examples and state-abstraction equivalence are in finite MDPs with finite state and action spaces; it does not analyze deep function approximation.