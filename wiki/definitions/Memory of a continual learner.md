---
type: definition
kind: quantity
summary: The number of bits in the finite memory state that a continual learner carries from one task to the next.
source: "[[chen2022memory]]"
locator: "Definition 2.5 and Remark 2.7"
review: draft
---

The **memory of a continual learner** is the number $M$ of bits in its finite memory state $M_\tau\in\{0,1\}^M$ after processing task $\tau$. The learner starts from $M_0\in\{0,1\}^M$, may sample arbitrarily many examples from each task in sequence, updates the state between tasks, and at the end outputs its predictor from the final state. This counts the learner's whole stored state in bits, not a number of retained examples.

```quote
A continual learner $\mathcal{A}$ with $m$ bits of memory is initiated with a memory state $M_{0}\in\{0,1\}^{m}$ and the learning process is divided into $k$ stages.
During the $i$-th stage, $\mathcal{A}$ can draw as many samples as it wants from $\mathcal{D}_{i}$ and use them to update the memory state from $M_{i-1}$ to $M_{i}\in\{0,1\}^{m}$ [...] At the end, $\mathcal{A}$ recovers a function
$h:\mathcal{X}\rightarrow\{0,1\}$ from $M_{k}$.
[...] Our memory bounds are measured in terms of bit complexity.
```

> [!notation]
> - $M$ — the number of bits of memory of the continual learner; the source writes it `m`. The memory state after task $\tau$ is $M_\tau\in\{0,1\}^M$; the source writes it `M_i`.
> - $\tau$ — a task index; the source writes it `i`.
> - $T$ — the number of tasks; the source writes it `k`.
> - $c_b$ — the description size of one data point in bits; the source writes it `b`.

## Remarks

- The source uses bit complexity because its data universe is finite with each point described by $c_b=\lceil\log_2|\mathcal{X}|\rceil$ bits (Remark 2.7).
- Because this is a bit count of the whole state, it is not a count of examples stored for replay; it applies to any continual learner, including one that stores parameters or samples.
