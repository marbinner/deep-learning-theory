---
type: assumption
summary: "The search for an optimal policy ranges over stationary policies: maps from states to actions that read no history, and deterministic ones are enough."
axis: architecture
source: "[[belomestny2026mathematical]]"
locator: "Section 2, Main setup; Section 3.1.2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

In a [[Discounted Markov decision process]], the policy class is the stationary policies: a policy $g$ maps each state to a distribution over actions, with no dependence on the time step or on the history of the run. Enlarging the class to policies that read the whole history does not improve performance, because there always exists an optimal stationary policy; and when the state space is discrete and the action space finite, an optimal policy can be taken deterministic and greedy with respect to the optimal action values.

```quote
However, enlarging the policy class in this way does not improve performance, as there always exists an optimal stationary policy; see, e.g., [77] (Theorem 6.2.10).
```

## Remarks

- The source cites Puterman (1994), Theorem 6.2.9, for the existence of a deterministic optimal policy once an optimal policy exists, and Theorem 6.2.10 for the existence when the state space is discrete and the action space finite; the survey states both for the finite tabular setting of its Chapters 3–6 (Section 3.1.2).
- This is a condition on the architecture of the policy in the sense of this wiki: the class of functions among which the policy is chosen. [[All stationary policies]] names the set; this note states that the set is enough.
- The source says an optimal policy can be taken deterministic, not that no randomized policy is better: the two claims agree in a finite MDP, where the maximum over stationary policies is attained at a deterministic one, but only the existence claim is quoted here.