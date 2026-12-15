---
type: definition
kind: property
summary: Delayed reinforcement is a reinforcement in which the outcome of a remote action is observed after a long horizon and decisions after that action do not influence the outcome significantly.
source: "[[pignatelli2023survey]]"
locator: "Section 5.1"
about: ["[[Credit assignment with delayed rewards]]"]
review: draft
---

A reinforcement is **delayed** when the outcome caused by an action, the **remote action**, is observed only after a long horizon of later decisions, and decisions taken after the remote action do not influence the outcome significantly. The later decisions are **irrelevant decisions**: they lie between the remote action and the delayed outcome but are not responsible for it. Assigning credit under delayed reinforcement therefore requires ignoring the irrelevant decisions and focusing on the remote action.

```quote
The second reason is delayed reinforcements: outcomes are only observed after a long time horizon, and any decision taken after the remote action does not influence the outcome significantly. [...] The main challenge with delayed reinforcements is in being able to ignore the series of irrelevant decisions that are encountered between the remote action and the delayed outcome, focus on the actions that are responsible for the outcome, and assign credit accordingly.
```

## Remarks

- The notion is weaker than a formal independence condition: the source says the later decisions do not influence the outcome significantly, and the inventory-control lemma of [[amiri2026delay]] gives a conditional-independence version in a specific model.
- It is distinct from delayed feedback in an episodic Markov decision process, where the feedback from an episode reaches the learner later, with the episode's states, actions and rewards observed together when it arrives ([[howson2021optimism]], Section 3).
- The source notes that most credit-assignment methods rely on temporal recency and that there is no agreed formal definition for diagnosing delayed effects ([[pignatelli2023survey]], Section 5.1).
