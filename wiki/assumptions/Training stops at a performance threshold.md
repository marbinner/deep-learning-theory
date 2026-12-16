---
type: assumption
summary: "A curriculum is measured by time to threshold, one of four metrics the survey names: how much faster an agent reaches a fixed return threshold on the target task through transfer than from scratch."
axis: algorithm
source: "[[narvekar2020curriculum]]"
locator: "Section 2.3, Section 3.3 and Section 3.4"
review: draft
---

One of the four metrics the survey names for a learned curriculum is time to threshold: how much faster an agent reaches an expected return of at least a fixed threshold $\delta$ on the target task when it transfers knowledge through a curriculum than when it learns the target task from scratch, measured in CPU time, wall clock time, episodes or number of actions.

```quote
One metric is time to threshold, which computes how much faster an agent can learn a policy that achieves expected return $G_{0}\geq\delta$ on the target task if it transfers knowledge, as opposed to learning the target from scratch, where $\delta$ is some desired performance threshold. Time can be measured in terms of CPU time, wall clock time, episodes, or number of actions taken.
```

> [!notation]
> - $G_0$ — the expected return of the agent on the target task.
> - $\delta$ — the fixed performance threshold the expected return must reach.

## Remarks

- The assumption adopts time to threshold as the counting rule for "reduce the total number of attempts" on this page: attempts are counted in CPU time, wall clock time, episodes or actions, and the comparison is against learning the target task from scratch. The survey names three other metrics — asymptotic performance, jumpstart and total reward — and this page does not adopt them.
- The survey lists three ways of counting the cost of a curriculum — generating and using it as a sunk cost (weak transfer); counting the cost of training on the intermediate tasks; counting both (strong transfer) — as separate settings (Section 3.4); this note names only the counting rule, not which of the three conventions a result uses.