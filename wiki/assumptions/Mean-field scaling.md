---
type: assumption
aliases: [Critical scaling, Output scale inverse to the width]
summary: The output scale of a two-layer network is inversely proportional to its width, the scaling at which the source says the dynamics converge to the mean-field limit instead of the lazy regime.
axis: regime
source: "[[chizat2019lazy]]"
locator: "Section 1.2"
models: ["[[Two-layer network]]"]
review: draft
---

Consider a [[Two-layer network with an output scale|two-layer network with an output scale]] $h_m$ whose output scale is the inverse of its width, $\alpha(m) = 1/m$, as the width $m$ grows. The product $m\,\alpha(m)$ then stays equal to $1$, so the second term of the bound of [[Sum of two-layer networks with an output scale]] does not vanish with it, and the source says that with this scaling the dynamics converge, as $m \to \infty$, to a non-degenerate dynamic described by a partial differential equation: the [[Mean-field limit (definition)|mean-field limit]].

```quote
In contrast, the critical scaling $\alpha(m)=1/m$, allows to converge as $m\to\infty$ to a non degenerate dynamic described by a partial differential equation and referred to as the mean-field limit [24, 7, 29, 33].
```

## Remarks

- This is the boundary of the lazy regime in the scale: the lazy regime arrives when $m\,\alpha(m) \to \infty$ ([[Sum of two-layer networks with an output scale]]), and this condition is the scaling for which it does not.
- The source observes it in an experiment: on the teacher-student task of its Section 3.1, the scaling $1/\sqrt{m}$ leads to lazy training with a poor generalization as $m$ increases, while the scaling $1/m$ keeps the test error relatively close to $0$ for large $m$ (Section 3.1, Figure 2(a)).
- The source writes the scale as `\alpha(m)`; the symbol $\alpha$ is the output scale of this wiki.