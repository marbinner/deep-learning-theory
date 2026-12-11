---
type: definition
kind: object
summary: "The set of every function that maps a state to a distribution over actions, with no dependence on the time step or on the history."
axis: architecture
source: "[[skalse2022defining]]"
locator: "Section 4.1"
review: draft
---

The set of all stationary policies is the set of every function that maps each state to a distribution over actions, with no dependence on the time step or on the history of the run. It contains the deterministic policies and the policies that randomize in every state, and in particular the policies that take every action with positive probability in every state.

```quote
A stationary policy is a function $\pi:S\rightarrow\Delta(A)$ that specifies a distribution over actions in each state, and a non-stationary policy is a function $\pi:(S\times A)^{*}\times S\rightarrow\Delta(A)$, where $*$ is the Kleene star.
```

## Remarks

- The source writes a policy as `π`; this note does not use the symbol, because $\pi$ is the wiki's circle constant.
- The set is a condition on the architecture in the sense of this wiki: it is the class of functions among which the policy is chosen. The source uses it as the policy set of a theorem about reward functions, not as a class of networks.
