---
type: assumption
summary: A learner sees a sequence of realizable binary classification tasks over a finite data universe and updates a finite memory between tasks.
axis: data
source: "[[chen2022memory]]"
locator: "Definition 2.5, Section 1.1, Remark 2.7"
review: draft
---

Let $\mathcal{C}$ be a hypothesis class of VC dimension $V$ over a finite data universe of description size $c_b$ bits. The learner faces $T$ tasks, each a distribution over the finite input space and binary labels; in the realizable setting there is one hypothesis $h\in\mathcal{C}$ with zero error on every task. A continual learner starts with an $M$-bit memory state, may draw as many samples as it wants from each task in sequence, updates its memory state after each task, and at the end outputs a function from the input space to binary labels that must have error at most $\varepsilon$ on every task with probability at least $1-\delta$. A proper learner outputs a hypothesis in $\mathcal{C}$; an improper learner may output any mapping.

```quote
#### Definition 2.5 (Continual learning) .

Let $\mathcal{H}$ be a hypothesis class with VC dimension $d$ over a data universe $\mathcal{X}$ of description size $b\coloneqq\lceil\log_{2}|\mathcal{X}|\rceil$.
In the continual learning problem over $\mathcal{H}$, a learner has sequential access to $k$ tasks, specified by $k$ data distribution $\mathcal{D}_{1},\ldots,\mathcal{D}_{k}$ over $\mathcal{X}\times\{0,1\}$. We will focus on the realizable setting: there exists a hypothesis $h\in\mathcal{H}$ such that $\ell_{\mathcal{D}_{i}}(h)=0$ for all $i\in[k]$.

A continual learner $\mathcal{A}$ with $m$ bits of memory is initiated with a memory state $M_{0}\in\{0,1\}^{m}$ and the learning process is divided into $k$ stages.
During the $i$-th stage, $\mathcal{A}$ can draw as many samples as it wants from $\mathcal{D}_{i}$ and use them to update the memory state from $M_{i-1}$ to $M_{i}\in\{0,1\}^{m}$: [...] At the end, $\mathcal{A}$ recovers a function
$h:\mathcal{X}\rightarrow\{0,1\}$ from $M_{k}$.
We say $\mathcal{A}$ is an $(\epsilon,\delta)$-continual learner for $\mathcal{H}$ over $k$ tasks if, with probability at least $1-\delta$, the function $h$ satisfies [...] for all $i\in[k]$.
Similar to the standard PAC model,
a learner is proper if it always outputs a hypothesis $h\in\mathcal{H}$.
```

> [!notation]
> - $T$ — the number of tasks in the sequence; the source writes it `k`.
> - $V$ — the VC dimension of the hypothesis class; the source writes it `d`.
> - $c_b$ — the description size of one data point in bits; the source writes it `b`.
> - $M$ — the number of bits of memory of the continual learner; the source writes it `m`.
> - $\varepsilon$ — the error tolerance on every task; the source writes `\epsilon`.
> - $\delta$ — the failure probability.
> - $\mathcal{C}$ — the hypothesis class; the source writes it `\mathcal{H}`.
> - $h$ — a hypothesis in the class that has zero error on every task.

## Remarks

- The source's displayed definition contains a typo in the inequality direction on the task error; Section 1.1 states the intended requirement as no more than $\varepsilon$ error on every distribution.
- The tasks are arbitrary realizable binary distributions; this condition does not relate the tasks by a latent subspace, rotation, or any ordering of difficulty.
