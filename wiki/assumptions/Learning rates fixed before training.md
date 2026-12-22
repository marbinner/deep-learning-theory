---
type: assumption
summary: "The learning rate of every step and every neuron is chosen before the first example is seen, and may be any number."
axis: algorithm
review: draft
---

The learning rate of each neuron at each step is a real number that is chosen before training. It does not depend on the examples or on the starting weights. Nothing else is asked: the rates may be of any size and sign, change from step to step and differ between neurons.

## Remarks

- **What it allows.** All schedules that are functions of the step: constant rates, decay, warm-up, cycles, restarts. Rates that are drawn at random are covered too if they are independent of the data and of the start, because a statement that holds for all fixed rates holds given the drawn ones.
- **What it excludes.** Methods that react to what they see, such as [[Adam]] or a schedule that waits for the loss to fall. Rates that know the start or the target.
