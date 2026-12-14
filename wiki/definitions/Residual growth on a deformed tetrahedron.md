---
type: definition
kind: quantity
summary: A growth calculation using the actual inputs and labels, with a scalar equation for the first residual and a mask for later ones.
assumes: ["[[Centered tetrahedral inputs with positive labels]]"]
uses: ["[[Successive growth times on tetrahedral inputs]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[Centered tetrahedral inputs with positive labels|four centered inputs with positive labels]]. For each neuron start the rescaled parameters $q=(\alpha,v)$ at $\xi_j$, output coordinate first. On the clock $\tau=\varepsilon^2t$, integrate

$$\frac{\mathrm d q}{\mathrm d\tau}=\nabla G_r(q),\qquad G_r(\alpha,v)=\frac{\alpha}{4}\sum_{i=1}^4 r_i(v^\top x_i)^3.$$

Start with $r_i=y_i$. As in the [[Successive growth times on tetrahedral inputs|regular tetrahedron recursion]], at the first finite divergence remove that neuron and keep the other trajectories at their current states. The time $T_h$ of the $h$th such arrival is absolute on this clock. Orient the diverging neuron's limiting unit direction to have $\alpha>0$. Its one positive projection selects the newly covered vertex.

**First switch.** If the first vertex selected is $j$, solve for $\beta$ and three positive numbers $u_i$ by

$$0<\beta<y_j,\qquad
u_i^2(y_i+\beta u_i^3)=y_j-\beta\quad(i\ne j),\qquad\sum_{i\ne j}u_i=1.$$

Set $r_j=y_j-\beta$ and $r_i=y_i+\beta u_i^3$ on the other vertices. Assume $\sum_{i\ne j}\sqrt{y_j/y_i}>1$. Each positive root decreases continuously as $\beta$ increases from zero to $y_j$. Their sum starts above one and ends at zero. This gives a unique solution by scalar bisection.

**Remaining switches.** After each later arrival, set the residual to zero on covered vertices and to the label on each remaining one. Use the actual $x_i$ in the field throughout. Stop when all vertices are covered or when there is no finite divergence. In the latter case the remaining times are infinite. The rule requires unique finite arrivals and limiting directions with a single positive projection at a new vertex.

Write $r^{[h]}$ for these residuals after $h$ arrivals and $D_h=\lVert r^{[h]}\rVert^2/8$ for the corresponding loss levels, starting at $h=0$.

> [!notation]
> - $q$ — rescaled four-vector of a surviving neuron.
> - $\alpha$, $v$ — output and input coordinates of the rescaled neuron.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\tau$ — physical training time multiplied by the squared scale.
> - $G$ — quartic potential for the current residual.
> - $r$ — vector of label residuals used by the growth rule, with $r^{[h]}$ its value after $h$ arrivals.
> - $h$ — number or index of arrivals.
> - $T_h$ — absolute time of arrival $h$ in the growth calculation.
> - $\beta$ — limiting first prediction at the winning vertex.
> - $u_i$ — magnitude of the negative projection on vertex $i$ divided by the winning projection.
> - $D_h$ — predicted loss level after $h$ arrivals.

## Derivation

The expansion of the velocity in the [[Residual growth time on tetrahedral inputs|residual equation]] uses only bounded inputs and residuals. The leading potential therefore has the same form on these inputs. The first switch solves the [[The first loss plateau on a centered tetrahedron depends on the labels and the winning vertex|single-neuron minimization]]. For unit labels it gives $\beta=54/61$ and $u_i=1/3$ even when a linear deformation changes every angle. The [[Successive loss drops on a deformed tetrahedron follow the residuals|deformation theorem]] gives conditions for the resulting recursion to describe the full flow.
