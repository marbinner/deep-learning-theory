---
type: assumption
summary: "The network has two bias-free ReLU units with inputs in the plane, and all of its six weights are trained."
axis: architecture
source: "[[zhao2026rare]]"
locator: "Section 3"
uses: ["[[Two-layer ReLU network with an unnormalized readout]]"]
review: draft
---

The model is the [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network with an unnormalized readout]] of width $m = 2$ on inputs $x \in \mathbb{R}^2$,

$$f(x; \theta) = V_1 \varphi(w_1^\top x) + V_2 \varphi(w_2^\top x) .$$

Both layers are trained, six numbers in all.

```quote
To make this precise, we work in a two-unit, bias-free ReLU network with inputs uniform on a disk. [...] trainable. The source and target labels are
```

> [!notation]
> - $V_j$ — the second-layer weight of unit $j$.
