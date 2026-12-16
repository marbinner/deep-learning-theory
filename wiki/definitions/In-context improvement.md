---
type: definition
kind: property
summary: A policy conditioned on task-related context improves its performance as the context grows, with its parameters fixed.
source: "[[moeini2025survey]]"
locator: "Section 1 and Section 2"
review: draft
---

A policy $g_\theta(\cdot\mid s, c)$ exhibits **in-context improvement** on a task when its performance improves as the information about the task in its context $c$ increases, with its parameters $\theta$ held fixed. The source describes the policy conditioned on a state $s$ and a context $c$ of task-related information, and calls in-context improvement the property that the performance of the policy improves as the length of $c$ grows, provided the context consists of information related to the task.

```quote
Some pretrained RL agents, however, can solve new tasks without updating any network parameters.
When evaluating such an agent on a new task,
the input to the agent includes both the current observation and additional context that helps the agent adapt to the new task.
For example, the context may include the agent’s history of observations and actions in this new task up to the current time step.
The remarkable ability of such agents to generalize to new tasks using context but without fine-tuning
is hypothesized (Duan et al., 2016; Laskin et al., 2023)
to arise from
the pretrained neural network implementing some (known or unknown) RL algorithm in its forward pass to process the context.
We refer to this behavior in the forward pass as in-context reinforcement learning (ICRL).
An immediate implication of ICRL is that the agent’s performance improves as the task-related information in the context accumulates,
a phenomenon called in-context improvement.
```

> [!notation]
> - $g_\theta(\cdot\mid s, c)$ — the policy's distribution over actions at state $s$ given context $c$, with parameters $\theta$; the source writes the policy as `\pi_{\theta}`.
> - $s$ — the current state.
> - $c$ — the context of task-related information given to the policy.

## Remarks

- In-context improvement is a property of the policy evaluated on a task, not a claim about the algorithm its forward pass implements. The survey separates it from in-context reinforcement learning, which is the behavior of conditioning the policy on context and adapting without parameter updates.
- The survey defines in-context improvement for control. It notes that RL algorithms for policy evaluation can also be implemented in the forward pass if the value-estimation network takes both the state and the context as input, and calls this ICRL for policy evaluation; it does not state an analogous improvement property for value estimates.
- The context must carry task-related information: a longer context of unrelated data is outside the condition the survey states.
