---
type: result
summary: "On the set of all stationary policies, two reward functions that are unhackable and neither constant on it order every pair of policies the same way."
rigor: proved
kind: corollary
provenance: published
source: "[[skalse2022defining]]"
locator: "Corollary 1"
assumes: ["[[Finite Markov decision process]]", "[[All stationary policies]]"]
independent-of: [target, objective, algorithm, initialization, regime]
about: ["[[Reward hacking]]"]
review: draft
---

Let the environment be a [[Finite Markov decision process]] and let the policy set be [[All stationary policies]]. Then any two reward functions that are unhackable on that set, and neither of which is constant on it, order every pair of policies in the set the same way. In the terms of [[Reward hacking (definition)]]: a non-trivial pair that is unhackable on the set of all stationary policies is equivalent on it. It follows that a non-trivial proxy that is not equivalent to a non-trivial true reward is hackable there.

```quote
In any $MDP\setminus\mathcal{R}$, any pair of reward functions that are unhackable and non-trivial on the set of all (stationary) policies $\Pi$ are equivalent on $\Pi$.
```

## Proof

The source proves it as Corollary 1 of Theorem 1 (Section 5.1). The set of policies that take every action with positive probability in every state is an open set of policies, and Theorem 1 says that on any policy set that contains an open set, an unhackable non-trivial pair is equivalent on that set. The equivalence then extends from the open subset to the whole set of stationary policies, because the state-action visit counts of the open subset form an open set in the space of visit counts (Section 5.1).

## Remarks

- The result is about reward functions and policies, not about a learning algorithm: it says that no non-trivial proxy on this policy set is unhackable, whatever algorithm searches the policies and however long it runs.
- The source's Theorem 1 is stronger in one direction and is stated for any policy set that contains an open set, which includes the set of all stationary policies, the set of nearly optimal policies and the set of nearly deterministic policies (Corollary 2). It is weaker in another: on a finite policy set that contains two policies differing in their state-action visit counts, a non-trivial unhackable partner that is not equivalent always exists (Theorem 2), so the conclusion depends on the policy set and is not a statement about every set of policies.
