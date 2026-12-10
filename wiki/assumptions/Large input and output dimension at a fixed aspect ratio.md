---
type: assumption
summary: The input and output dimensions grow without bound together, with their ratio converging to a constant.
axis: regime
source: "[[lampinen2019analytic]]"
locator: "Section 2.1"
review: draft
---

The input dimension $d$ and the output dimension $c$ of a [[Deep linear network (definition)|deep linear network]] grow without bound together, with their ratio converging to a constant in $(0, 1]$,

$$\frac{c}{d} \to \mathcal{A},$$

so that the teacher has no more outputs than inputs.

```quote
We work in the limit $\overline{N_{1}},\overline{N_{3}}\rightarrow\infty$ with an $O(1)$ aspect ratio $\mathcal{A}=\overline{N_{3}}/\overline{N_{1}}\in(0,1]$ so that the teacher has fewer outputs than inputs.
```

> [!notation]
> - $\mathcal{A}$ — the aspect ratio: the limit of the output dimension over the input dimension.

## Remarks

- The source writes the input and output dimensions as `\overline{N}_1` and `\overline{N}_3`; this note writes $d$ and $c$.
- The condition is the [[Proportional asymptotics|proportional limit]] of this setting, with the sizes being the input and output dimensions rather than the samples and the parameters.
