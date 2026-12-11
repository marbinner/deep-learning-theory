---
type: result
summary: When the training tasks are diverse, the transfer learning risk of a representation learned from them decays with the number of tasks and samples and leaves a new task needing only the task-specific function class.
rigor: proved
kind: theorem
provenance: published
source: "[[tripuraneni2020theory]]"
locator: "Abstract and Theorem 3"
assumes: ["[[Two-stage transfer learning (definition)]]", "[[Common input distribution across tasks]]", "[[Realizable composite target]]", "[[Bounded Lipschitz loss and composition]]", "[[Task diversity]]"]
independent-of: [regime, architecture, initialization]
quantity: ["[[Transfer learning risk]]"]
about: ["[[Fine-tuning theory]]"]
review: draft
---

Take [[Two-stage transfer learning (definition)]] with $T$ training tasks, $n$ samples from each, and $n_0$ fresh samples from a new task. Let the tasks share their input distribution ([[Common input distribution across tasks]]), let the true representation and task functions be [[Realizable composite target|realizable]] in the classes $\mathcal{G}$ and $\mathcal{F}$, let the loss satisfy [[Bounded Lipschitz loss and composition]], and let the training tasks be $(\nu,\varepsilon)$-[[Task diversity|diverse]].

Then, with high probability over the draw of the data, the [[Transfer learning risk]] is at most

$$\tilde O\left(\frac{1}{\nu}\left(\sqrt{\frac{C(\mathcal{G})+T\,C(\mathcal{F})}{nT}}\right)+\sqrt{\frac{C(\mathcal{F})}{n_0}}\right)+\varepsilon,$$

up to constants and logarithmic factors, where $C(\cdot)$ is the complexity of a function class.

```quote
We provide new statistical guarantees for transfer learning via representation learning–when transfer is achieved by learning a feature representation shared across different tasks. This enables learning on new tasks using far less data than is required to learn them in isolation. Formally, we consider $t+1$ tasks parameterized by functions of the form $f_{j}\circ h$ in a general function class $\mathcal{F}\circ\mathcal{H}$, where each $f_{j}$ is a task-specific function in $\mathcal{F}$ and $h$ is the shared representation in $\mathcal{H}$. Letting $C(\cdot)$ denote the complexity measure of the function class, we show that for diverse training tasks (1) the sample complexity needed to learn the shared representation across the first $t$ training tasks scales as $C(\mathcal{H})+tC(\mathcal{F})$, despite no explicit access to a signal from the feature representation and (2) with an accurate estimate of the representation, the sample complexity needed to learn a new task scales only with $C(\mathcal{F})$.
```

> [!notation]
> - $C$ — the complexity of a function class.

## Proof

In the source, Appendix A: Theorem 1 bounds the task-averaged representation difference, Theorem 2 bounds the new-task risk at a fixed representation, and Theorem 3 combines them through the diversity condition. The chain rule for Gaussian complexities (Theorem 7 of the source) separates the complexity of the representation class from that of the task-function class.

## Remarks

- The source writes the number of training tasks as `t`, the fresh samples as `m`, the representation class as `\mathcal{H}` and the number of samples per task as `n`. This note writes $T$, $n_0$, $\mathcal{G}$ and keeps $n$, because the wiki uses $t$ for time, $m$ for a width and $\mathcal{H}$ for a reproducing kernel Hilbert space.
- The source states this scaling in the Introduction, with the first term divided by $\nu$; the paragraph after Theorem 3 states the leading-order terms with $C(\mathcal{H})+tC(\mathcal{F})$ in the numerator and without the $1/\nu$ (Section 3.3). The $+\varepsilon$ is the additive diversity slack of the theorem, which the Introduction's informal display leaves out. The second term does not contain the representation class: with an accurate representation, a new task needs only the task-specific class.
- The source compares this with learning the new task in isolation, whose excess risk scales as $\tilde O(\sqrt{C(\mathcal{F}\circ\mathcal{G})/n_0})$: when $n$ and $T$ are large and $n_0$ is small, the representation learned from the training tasks removes the cost of learning the representation from the new task's samples.
- The theorem holds for any number of tasks and samples, which is why the regime is not a condition; the two-stage procedure has no initialization to fix.