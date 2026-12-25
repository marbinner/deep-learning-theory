---
type: assumption
summary: "Every label is plus or minus one, and its mean given the input is a fixed function of the coordinate of the input along one hidden direction."
axis: target
implies: ["[[Label whose mean depends on one hidden direction]]"]
review: draft
---

There is a unit vector $w^\star\in\mathbb{R}^d$ and a measurable function $\bar y:\mathbb{R}\to[-1,1]$ that does not depend on $d$. Every label is $y\in\{-1,1\}$, with

$$\mathbb{E}[y\mid x]=\bar y(\langle w^\star,x\rangle).$$

> [!notation]
> - $w^\star$ — the hidden direction, a unit vector.
> - $\bar y$ — the mean of the label as a function of the coordinate of the input along the hidden direction.

## Remarks

- **What it allows.** Noise in the labels: a label that is flipped with some probability, also with one that depends on $\langle w^\star,x\rangle$, only changes $\bar y$. Functions $\bar y$ with jumps, such as the sign of a polynomial.
- **What it buys.** The square of the label is one. So the size of the noise in a gradient step does not depend on the overlap with the hidden direction, and only the sign of the step carries the signal.
- It is the case of [[Single-index models]] with [[Binary labels in plus or minus one]] and noise.
