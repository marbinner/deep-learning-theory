---
type: definition
kind: procedure
family: schedule
axis: algorithm
aliases: [Step decay schedule, Multi-step decay]
summary: The rule that holds the learning rate constant and multiplies it by a constant factor at a fixed set of steps.
source: "[[he2016deep]]"
locator: "Section 4.2"
about: ["[[Learning rate schedules and warmup]]"]
warmup: no
decay: step
review: draft
---

**Step decay** is the learning-rate schedule that holds the rate constant except at a fixed set of steps, where it multiplies it by a constant factor. With milestones $t_1 < \dots < t_k$ and a factor $\gamma \in (0, 1)$, the rate at step $t$ is

$$\eta_t = \eta_0\, \gamma^{\sum_{i=1}^{k} \mathbf{1}\{t_i \le t\}},$$

so the rate is $\eta_0$ before $t_1$, $\eta_0 \gamma$ from $t_1$ to $t_2$, and so on: it is piecewise constant and falls discontinuously at each milestone. [[he2016deep]] train their residual networks on CIFAR-10 with two milestones at $32{,}000$ and $48{,}000$ of the $64{,}000$ steps, an initial rate of $0.1$ and a factor of $1/10$.

```quote
We start with a learning rate of 0.1, divide it by 10 at 32k and 48k iterations, and terminate training at 64k iterations, which is determined on a 45k/5k train/val split.
```

> [!notation]
> - $\gamma$ — the factor by which the learning rate is multiplied at each milestone.

## Remarks

- The source gives one instance of the rule: it divides the rate by 10, which is a factor of $1/10$, at the milestones 32,000 and 48,000 of a run of 64,000 iterations (Section 4.2); the formula above states the rule for any factor and any set of milestones.
- The same paper's ImageNet recipe divides the rate by 10 when the error plateaus rather than at fixed iterations (Section 3.4), which is a different rule and not the one this entry defines.
- The rate is a step function, constant between milestones and discontinuous at each, while the rate of [[Cosine decay]] falls continuously.
- The rule itself does not raise the rate at the start: the source begins at 0.1 and only divides it. It adds a warmup at 0.01, until the training error is below 80%, to its 110-layer CIFAR network and then returns to 0.1 (Section 4.2), so the rise is a separate choice and not part of this schedule.
- [[loshchilov2017sgdr]] describe the same rule as a common schedule that holds the rate constant and divides it by a fixed constant at approximately regular intervals, and give the schedule of Zagoruyko and Komodakis (2016) as an example (Section 1).
