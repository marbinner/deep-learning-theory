---
type: assumption
summary: After pretraining, the agent adapts to a new task by conditioning its policy on an interaction history in its context, with its network parameters fixed.
axis: algorithm
source: "[[laskin2022incontext]]"
locator: "Section 4.3"
review: draft
---

After pretraining, the agent is evaluated on a new task without updating its network parameters. Its action at each step is produced by a forward pass that conditions on its current observation and on a context consisting of previous transitions or episodes in that task. In the source the context is a queue of the last $c$ transitions, and the transformer interacts with the environment to fill its own context, without demonstrations.

```quote
After pre-training, the AD transformer $P_{\theta}$ can reinforcement learn in-context. Evaluation is exactly the same as with an in-weights RL algorithm except the learning happens entirely in-context without updating the transformer network parameters. Given an MDP (or POMDP), the transformer interacts with the environment and populates its own context (i.e. without demonstrations), where the context is a queue containing the last $c$ transitions. The transformer’s performance is then evaluated in terms of its ability to maximize return. For all evaluation runs, we average results across 5 training seeds with 20 evaluation seeds each for a total of 100 seeds. A task $\mathcal{M}$ is sampled uniformly from the test task distribution and fixed for each evaluation seed. The aggregate statistics reported reflect multi-task performance. We evaluate for 1000 and 160 episodes for the Dark and Watermaze environments respectively and plot performance as a function of total environment steps at test-time.
```

> [!notation]
> - $P_\theta$ — the pretrained transformer with parameters $\theta$; the source writes it `P_{\theta}`.
> - $c$ — the length of the context given to the transformer: the number of recent transitions that the transformer conditions on; the source writes it `c`.

## Remarks

- The source says the transformer can also be prompted with external data, such as a partial demonstration, before it interacts; the condition says only that no parameter update occurs during evaluation.
- In the online evaluation of [[Decision-pretrained transformer|DPT]], the in-context dataset starts empty and each episode's transitions are appended to it, again with no parameter updates.
- This is a condition on the evaluation algorithm. The training algorithm and objective are fixed separately, for example by [[Algorithm distillation]] or [[Decision-pretrained transformer]].
