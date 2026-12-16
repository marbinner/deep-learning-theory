---
type: assumption
summary: The source trains Algorithm Distillation variants with different context sizes and finds multi-episodic contexts of two to four episodes necessary for near-optimal in-context learning, with initial signs near one episode.
axis: regime
source: "[[laskin2022incontext]]"
locator: "Section 5, Figure 7"
review: draft
---

In the context-size experiment, the source trains several Algorithm Distillation variants with different context sizes on the Dark Room environment. It reports that multi-episodic contexts of 2 to 4 episodes are necessary to learn a near-optimal in-context RL algorithm, and that initial signs of in-context RL begin to emerge when the context size is roughly the length of an episode. The context queue contains transitions from the task being solved, and the varied quantity is the context size.

```quote
We’ve hypothesized that AD requires sufficiently long (i.e. across-episodic) contexts to in-context reinforcement learn. We test this hypothesis by training several AD variants with different context sizes on the Dark Room environment. We plot the learning curves of these different variants in Fig. 7 and find that multi-episodic contexts of 2-4 episodes are necessary to learn a near-optimal in-context RL algorithm. Initial signs of in-context RL begin to emerge when the context size is roughly the length of an episode. The reason for this is likely that the context is large enough to retrain across-episodic information – e.g., at the start of a new episode, the context will be filled with transitions from most of the previous episode.
```

## Remarks

- The finding [[Multi-episode context is needed for Algorithm Distillation to learn in context]] reports the multi-episodic context sizes needed for near-optimal in-context learning and the initial signs near one episode; this condition records the context-setting of that experiment.
- The condition is about the amount of history in the context, not the architectural context window or the number of training tasks.
- The source states the finding in Section 5 for the Dark Room environment; the Figure 7 caption names Dark Key-to-Door.
