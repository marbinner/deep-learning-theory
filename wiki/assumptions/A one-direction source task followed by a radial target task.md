---
type: assumption
summary: "The network is first trained on a label that is one ReLU of the first coordinate, and then on the norm of the input, which no single ReLU unit fits."
axis: target
source: "[[zhao2026rare]]"
locator: "Section 3"
review: draft
---

Training has two phases with different labels on the same distribution of inputs $x \in \mathbb{R}^2$. In the source phase the label is the positive part of the first coordinate of $x$. In the target phase it is $\lVert x \rVert$.

```quote
The source depends on one direction; the target is radial and rewards opposed units. [...] Theorem 1 uses SGD in both phases.
```

## Remarks

- The source task is fitted by one ReLU unit, so it pulls two units to one direction.
- On the target task, two units with one direction are one unit, and half the mean squared error is then at least $1 - 4/\pi^2 \approx 0.595$. Two opposite units reach less than $0.27$ (Section 3). The threshold $0.4$ that the results use lies between the two.
