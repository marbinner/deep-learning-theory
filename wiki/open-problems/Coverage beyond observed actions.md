---
type: open-problem
summary: "When can an offline learner reliably compare actions absent from a given state by exploiting their effects in related states?"
home: "[[Open problems]]"
prerequisites: ["[[Discounted Markov decision process]]", "[[Linear MDP]]", "[[Value-function realizability]]"]
status: open
review: draft
---

> [!open]
> When can an offline learner, given only a batch of transitions, reliably compare actions that are absent from the batch at a given state by using what the batch shows about their effects in related states?

## The question

An offline learner receives a batch of state-action-reward-next-state transitions and must return a policy or a ranking of actions at every state. At a state where the batch contains only some actions, comparing the absent actions requires generalizing through structure shared across states: a class of action-value functions closed under Bellman backups, a model class, shared features, or a dual function tied to the Bellman equation. The question asks when such a comparison can be made with a polynomial number of samples, that is, with a PAC guarantee or a minimax rate that scales polynomially in the horizon or discount factor, the state and action counts or feature dimension, the logarithm of the function-class size, and a stated coverage parameter.

Two sides of the setup are in tension. The representation condition says how the learner can evaluate the Bellman backup of an action it has not seen at a state: [[Value-function realizability]] and [[Bellman completeness]] for value-based classes, [[Model realizability]] for model-based learning, or realizability of a target function and a dual function for minimax methods. The coverage condition says which state-action distributions the batch samples well enough: [[Full concentratability]] requires every policy-induced distribution to be covered, while [[Single-policy concentrability]], [[Partial coverage under one comparator policy]], and [[Feature covariance coverage along the optimal trajectory]] require only one comparator policy or the features along its trajectory.

No cited paper states this exact question as a formal conjecture, so the page states none of its own. The closest published formal statement is Conjecture 8 of [[chen2019information]], which asks whether under full concentratability and a realizable value class, without Bellman completeness, a value-profile algorithm can be forced to require super-polynomial sample complexity:

![[Value profiles plus realizability do not give polynomial sample complexity]]

[[foster2022barriers]] proves this conjecture in the positive: its lower-bound families satisfy full concentratability and all-policy realizability, have a value class of size two, and require a number of samples polynomial in the state-space size, even for algorithms that see the state identities rather than only value profiles:

![[Realizability and concentrability require polynomially many samples in the state space]]

Before that proof, [[xie2021batch]] showed that realizability alone does suffice when the data satisfy the stronger condition of [[Pushforward concentrability]]. That positive result speaks against the conjecture's picture but does not refute it, because pushforward concentrability is stronger than full concentratability and the source says the hardness conjecture remained open:

![[Batch value-function tournament learns with only realizability under pushforward concentrability]]

As this page frames the question, two things are missing for a precise statement of it. The first is a definition of "compare actions absent from a state" that goes beyond policy suboptimality: one would need an error for the ranking or values of actions whose density at that state is zero in the batch but which may occur in related states. The second is a coverage parameter and a class restriction that make such a comparison meaningful without a model of the whole environment, for example a condition on the Bellman backups of the class at states reached by the comparator or a value-profile access condition. The cited results below state suboptimality bounds for a policy chosen from the batch; they do not state bounds on the error of arbitrary action-value comparisons.

## What is known

Four groups of results answer neighboring questions. All of them assume bounded reward and either an i.i.d. batch or a compliant dataset; the value-based results assume a finite function class, a known linear feature map, or a known RKHS kernel, and the model-based result is information-theoretic.

**Full coverage and value-function approximation.** For a finite class closed under the Bellman operator, full concentratability is enough to recover a near-optimal policy from a batch with a polynomial number of samples:

![[Fitted Q-iteration needs full coverage and Bellman completeness]]

The coverage assumption is not an artifact of the analysis or of the choice of data distribution in the worst case. Even when a value class and an auxiliary class satisfy realizability and completeness for every MDP in a family, some MDP in the family defeats every batch algorithm if no constraint is placed on the occupancies induced by the MDP and the data distribution:

![[Without full coverage batch value-based learning has exponential sample complexity]]

The representation burden can be shifted from a value class to a model class. If a model class contains the true MDP, the value and backup classes built from it satisfy completeness automatically, so full coverage plus model realizability suffices for an information-theoretic algorithm:

![[Batch model-based reinforcement learning needs only model realizability and full coverage]]

[[chen2019information]] draws two separate conclusions: its lower bound shows that low concentratability is necessary even with realizable and complete classes (Section 4.1, Theorem 4), and its Corollary 6 shows that batch model-based RL can succeed with realizability as the only representation condition, still with the concentratability coefficient in its sample bound.

**Coverage of one policy rather than every policy.** In tabular discounted MDPs, [[Single-policy concentrability]] measures only the discount occupancy of one optimal policy, rather than the maximum over all policies. Pessimistic value iteration with a lower confidence bound adapts to that coefficient:

![[Tabular pessimism adapts to single-policy coverage]]

An information-theoretic lower bound shows that this dependence on the optimal policy's coverage is real, with an imitation-learning rate when coverage is near-perfect and a coverage-dependent square-root term otherwise:

![[Single-policy coverage sets the tabular minimax rate]]

The upper and lower bounds match when the coefficient is close to one and when it is bounded away from one, but differ in the intermediate regime; the source leaves that regime open. Both statements are tabular, with no function approximation.

In a [[Linear MDP]], coverage can be weakened further to a condition on the features visited along the optimal policy's trajectory, with no uniform coverage of all states and actions and no fixed behavior policy:

![[Linear MDP pessimism needs feature-space coverage along the optimal trajectory only]]

Under a high-probability covariance-domination event along that trajectory, the data-dependent uncertainty bound becomes a square-root-in-trajectory-count rate:

![[Linear MDP coverage along the optimal trajectory gives a root-K rate]]

Theorem 4.4 only needs [[Compliant dataset|compliance]] of the trajectories with the MDP and a known linear feature map; Corollary 4.5 additionally assumes a high-probability event that the batch feature covariance covers the optimal trajectory's covariance, under which the bound becomes a square-root-in-trajectory-count rate. Both are statements about suboptimality, not about comparing an arbitrary action with zero observation at a state.

**Realizability of the value function and a dual function without Bellman completeness.** For general finite function classes, entropy-regularized minimax soft-Q-learning avoids completeness and needs only partial coverage of one comparator policy:

![[Minimax soft-Q-learning learns under partial coverage with only realizability]]

The ordinary Q-learning version avoids the entropy regularization and, when the optimal action-value gaps have a hard margin, gets a sample complexity whose inverse-tolerance exponent is two; with a finite soft-margin exponent its inverse-tolerance exponent is two plus four divided by that exponent, which can exceed the soft-Q exponent of eight and is not uniformly faster. It needs an additional soft margin on the optimal action-value gaps and restricts its greedy step to actions supported by the behavior policy:

![[Minimax Q-learning learns under partial coverage and a soft margin]]

Both results replace Bellman completeness by realizability of the target action value and a Lagrange multiplier, together with finite per-step behavior ratios and a model-free concentrability coefficient. The soft-Q result has inverse-tolerance exponent eight; the ordinary Q result has inverse-tolerance exponent two plus four divided by the soft-margin exponent, which becomes two for a hard margin and can exceed eight for a finite soft margin, pays with the margin assumption, and still does not choose actions outside the batch support at a state.

Across these results, [[rashidinejad2021bridging]] requires coverage of one comparator policy in tabular MDPs; [[jin2020pessimism]] assumes a known linear feature map and compliance for its linear-MDP bound, and for its RKHS extension a known RKHS kernel, compliance, and the Bellman-closure condition of Assumption 4.8, and obtains a bound in terms of feature uncertainty along the optimal trajectory, with a rate under a feature-covariance coverage event; [[uehara2023offline]] assumes partial coverage of one comparator policy together with finite per-step behavior ratios and a model-free concentrability coefficient. On representation, [[chen2019information]]'s model-based result assumes a realizable model class, while its value-based results assume Bellman completeness; [[uehara2023offline]] replaces Bellman completeness by realizability of the target action value and a Lagrange multiplier.

## What a solution would have to show

A solution to the page's question would give conditions on the data distribution, the MDP structure, and the function or feature class that are necessary and sufficient for comparing actions absent from a state with polynomial sample complexity. It could take a positive or a negative form.

The positive form would be an algorithm and a PAC or expected-suboptimality bound for a learner whose comparator policy may take actions that are never observed at the current state, under a coverage condition that covers the state-action pairs the comparator visits while allowing the learner to use the shared representation to rank the off-support actions. The bound would have to say how the error on an off-support action is controlled by its Bellman backup or feature representation and by observations of related state-action pairs, and it would have to hold for a class or feature map that can be checked without knowing the whole MDP. The results stated above bound suboptimality under their stated conditions: [[Minimax Q-learning learns under partial coverage and a soft margin]] restricts its greedy policy to the behavior support; [[Tabular pessimism adapts to single-policy coverage]] and [[Linear MDP pessimism needs feature-space coverage along the optimal trajectory only]] bound suboptimality through the optimal policy's occupancy or feature uncertainty along its trajectory, and [[Linear MDP coverage along the optimal trajectory gives a root-K rate]] converts the latter into a rate under its feature-covariance coverage event; [[Fitted Q-iteration needs full coverage and Bellman completeness]] and [[Batch model-based reinforcement learning needs only model realizability and full coverage]] assume [[Full concentratability]].

The negative form would be a family of MDPs, function classes, and data distributions satisfying a weaker coverage condition, on which no batch algorithm can rank off-support actions polynomially. [[Without full coverage batch value-based learning has exponential sample complexity]] gives such a lower bound for any data distribution and any batch algorithm, with an adversary choosing an MDP from the worst-case MDP family, and [[Single-policy coverage sets the tabular minimax rate]] gives one in tabular MDPs with a faithful single-policy coefficient. In a different direction, [[Realizability and concentrability require polynomially many samples in the state space]] proves [[Value profiles plus realizability do not give polynomial sample complexity]] in the positive, with full concentratability and realizability but without value-profile access restrictions; it shows that the state-space size enters the sample complexity when only realizability and concentratability are imposed.

What the results above leave out is therefore substantial. They are proved for finite classes, tabular MDPs, known linear feature maps, or known RKHS kernels; none treats deep networks or arbitrary learned nonlinear features. They assume i.i.d. batches or compliant trajectories, and several require bounded behavior-policy ratios or access to the behavior policy. The only lower bound that avoids full coverage is tabular or feature-specific. The intermediate single-policy coverage regime and the necessity of Bellman completeness remain open, and no result in this list bounds the error of comparing two actions that are both absent from a state's batch support by means of their effects in other states alone.

## Approaches tried

The full-coverage value-based approach. [[chen2019information]] analyzes fitted Q-iteration and a minimax Bellman-error variant under concentratability, realizability, and Bellman completeness. It proves polynomial bounds when the class is closed under the Bellman operator and shows that the bound depends linearly on the concentratability coefficient. It stops at the representation condition: its worst-case lower bound keeps realizability and completeness and instead removes any restriction on the induced occupancies, and its attempt to show that realizability alone fails leads only to the value-profile conjecture. [[foster2022barriers]] later proves that conjecture with a state-space-dependent lower bound, while [[xie2021batch]] gives a polynomial algorithm under the stronger pushforward concentrability condition.

The model-based approach. The same paper shows that an information-theoretic algorithm taking a realizable model class as input obtains the value-based bound without assuming a closed value class, because the Bellman-backup classes built from the model class satisfy completeness. This approach stops at an existential algorithm and at full coverage; it does not give a practical model-learning procedure or handle partial coverage, and it does not settle whether a value-based learner can avoid completeness.

The tabular pessimism approach. [[rashidinejad2021bridging]] introduces single-policy concentrability and value iteration with a lower confidence bound, splitting the batch across iterations and keeping monotone improvements. It proves an upper bound linear in the coverage coefficient under the square root and an information-theoretic lower bound with an imitation-learning term and a term in the coefficient minus one. It stops at tabular MDPs, leaves a gap between the bounds in the intermediate coverage regime, and notes that its horizon dependence is loose by a factor of the squared effective horizon.

The linear-MDP pessimism approach. [[jin2020pessimism]] applies pessimistic value iteration to linear MDPs with compliant data, obtains a suboptimality bound in terms of feature-space uncertainty along the optimal trajectory, and turns it into a rate under a high-probability feature-covariance coverage event. It covers known linear features and extends to known RKHS kernel approximation with data splitting under the Bellman-closure condition of Assumption 4.8; it does not provide a model-free procedure for choosing the feature map or a guarantee for arbitrary learned nonlinear features.

The minimax dual approach. [[uehara2023offline]] formulates the Bellman equation as a Lagrangian saddle-point problem and uses realizability of the target action value and a dual function to avoid Bellman completeness, proving PAC bounds under partial coverage for a soft-Q algorithm and an ordinary Q algorithm with a soft margin. It stops at finite function classes, bounded behavior ratios, and finite model-free concentrability; the soft-Q theorem has inverse-tolerance exponent eight, while the ordinary Q theorem has inverse-tolerance exponent two plus four divided by the soft-margin exponent, which is two for a hard margin but can exceed eight for a finite soft margin; the ordinary Q algorithm restricts its actions to the behavior support, and the inner maximization is not given a general optimization guarantee for deep networks.

The value-profile and bisimulation directions. [[chen2019information]] also observes that for piecewise-constant classes under a state abstraction, Bellman completeness is equivalent to bisimulation of the abstraction, which identifies a structural family where the representation condition holds; and it eliminates two standard lower-bound routes for showing that realizability alone is insufficient. [[xie2021batch]] then gives a positive result under pushforward concentrability, and [[foster2022barriers]] proves the value-profile conjecture in the positive under full concentratability and all-policy realizability, with lower bounds polynomial in the state-space size.

No figure illustrates this page: none of the figures of `dlt figures` plots an offline coverage or sample-complexity trade-off of this kind, and a figure showing what no cited statement says would be original research.
