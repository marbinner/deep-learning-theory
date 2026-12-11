---
type: definition
kind: procedure
family: schedule
summary: "The schedule that sets the same learning rate at every step of training."
axis: algorithm
source: "[[smith2018decay]]"
locator: "Section 5.1"
about: ["[[Learning rate schedules and warmup]]"]
warmup: no
decay: constant
review: draft
---

A **constant learning rate** is the schedule that holds the learning rate fixed throughout training, so that at every step $t$

$$\eta_t = \eta .$$

[[smith2018decay]] hold the learning rate constant throughout training in the schedule they call "Increasing batch size", where the [[Noise scale of the SGD trajectory|noise scale of the trajectory]] is reduced by raising the batch size instead of by decaying the rate.

```quote
In “Increasing batch size”, we hold the learning rate constant throughout training, and increase the batch size by a factor of 5 at every step.
```

## Remarks

- The source states the schedule for its [[CIFAR-10]] experiment with a "16-4" wide ResNet, where the batch size rises by a factor of five at each step; what the entry records is the schedule itself, not the source's proposal to replace the decay of the rate by the growth of the batch.
- The learning rate is the same at every step but need not be the same across runs: the value of $\eta$ is a hyper-parameter of the run, and the schedule fixes only that it does not change during training.
