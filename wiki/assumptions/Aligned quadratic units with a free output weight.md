---
type: assumption
summary: "A bias-free network squares the preactivation of each hidden unit. The first input weight starts at the output weight times the square root of two. The second starts at one."
axis: [architecture, initialization]
models: ["[[Two-layer network]]"]
uses: ["[[Two-layer network (definition)]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Two-layer network]]", "[[Neural tangent kernel]]", "[[Predicting the learned function from early training]]"]
review: draft
---

In dimension two use the [[Two-layer network (definition)|two-layer network]]

$$f_t(x)=\frac1m\sum_{j=1}^m a_j(t)\big(u_j(t)x^{(1)}+v_j(t)x^{(2)}\big)^2.$$

The superscripts on the input denote its coordinates. Initialize each unit with

$$a_j(0)=z_j,\qquad u_j(0)=\sqrt{2}\,z_j,\qquad v_j(0)=1,\qquad \frac18\leq z_j\leq\frac38.$$

All weights are trainable. The initialization can contain repeated values and need not come from a random draw.

> [!notation]
> - $u_j$ — first input weight of unit $j$.
> - $v_j$ — second input weight of unit $j$.
> - $z_j$ — initial output weight of unit $j$.

## Remarks

The relation between first input and output weights holds only at initialization by assumption. Whether it persists depends on the training example and the update rule.
