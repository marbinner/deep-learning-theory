---
type: definition
kind: procedure
summary: An algorithm whose behaviour is fixed by a parameter string that depends on the task, and which may be any function of the parameters and the input.
axis: algorithm
source: "[[adler2024complexity]]"
locator: "Section 2.1"
review: draft
---

Let $\mathcal{X}$ be an input space, $\mathcal{Y}$ an output space, and $\mathcal{G}$ a class of functions from $\mathcal{X}$ to $\mathcal{Y}$. An algorithm $T$ is **parameter-driven** for $\mathcal{G}$ when there is a map $P$ from $\mathcal{G}$ to strings such that, for every task $G$ in $\mathcal{G}$ and every input $x$, the algorithm run with the parameters $P(G)$ returns $G(x)$. The parameters may be any function of the task and the algorithm may be any function of the parameters and the input, so the class contains every network whose weights are the parameters and whose architecture is fixed.

> [!notation]
> - $\mathcal{G}$ — the class of tasks: functions from the inputs to the outputs.
> - $G$ — one task in $\mathcal{G}$.
> - $T$ — the algorithm.
> - $P(G)$ — the parameter string of the task $G$.

```quote
We say $T$ is a parameter driven algorithm for $\mathcal{F}$ if there exists a parameterization function $P:\mathcal{F}\to\{0,1\}^{*}$ such that

$$\forall F\in\mathcal{F},\;\forall u\in U,\quad T\bigl(P(F),\,u\bigr)\;=\;F(u).$$
```

## Remarks

The definition is the lower-bound model of the paper, and it is deliberately general: the paper imposes no constraint on how $T$ computes, and says that its lower bounds therefore apply to networks with any structure and activation function. The paper extends it to algorithms that may be wrong on a fraction of the inputs, and [[Computing features in superposition needs a parameter description that grows with the number of features]] uses that extension.

A network trained on one task is a parameter-driven algorithm for that single task, since its trained weights are one such parameter string; the definition is aimed at a fixed architecture asked to perform many tasks by being given different weights.
