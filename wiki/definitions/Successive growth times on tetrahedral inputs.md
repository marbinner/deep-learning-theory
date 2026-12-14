---
type: definition
kind: quantity
summary: A recursion from the starting weights that changes the residual after each arrival, keeping the state of every neuron still to grow.
assumes: ["[[Tetrahedral inputs with unit labels]]"]
uses: ["[[Residual growth time on tetrahedral inputs]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use the [[Residual growth time on tetrahedral inputs|residual growth equation]] on the [[Tetrahedral inputs with unit labels|tetrahedron]]. For each remaining neuron $q=(\alpha,v)$, with rescaled output and input weights in that order, integrate

$$\frac{\mathrm d q}{\mathrm d\tau}=\nabla G_r(q),\qquad G_r(q)=\frac{\alpha}{4}\sum_i r_i(v^\top x_i)^3.$$

The **successive growth times** $T_1,\ldots,T_4$ are the successive first divergence times on this same clock. Use the following rules.

1. Start at the unscaled vectors $\xi_j$ with all four residuals one. Each vector has nonzero entries and a unique smallest magnitude. The first arrival is the minimum [[Growth time of a neuron on tetrahedral inputs|growth time]].
2. At each finite arrival remove the diverging neuron. Its peak is the vertex of largest signed prediction in its limiting direction. Equivalently, maximize $\alpha v^\top x_i$ in the normalized direction. Mark this vertex covered. **Keep the states of all surviving neurons** at this time.
3. With one vertex covered, set its residual to $7/61$ and the others to $63/61$. With two or three covered, set their residuals to zero and the others to one. Restart the equation there and repeat until all four vertices are covered.

Stop if no remaining neuron diverges in finite time, setting all further times to infinity. A tie for a finite arrival, a missing or tied limiting peak, or a repeated peak leaves this rule undefined. A divergence refers only to the auxiliary equation.

Write $r^{[h]}$ for the residual after $h$ arrivals, including the initial state at $h=0$, and $D_h=\lVert r^{[h]}\rVert^2/8$. The proposed sequence of losses is

$$D_0=\frac12,\qquad D_1=\frac{49}{122},\qquad D_2=\frac14,\qquad D_3=\frac18,\qquad D_4=0.$$

> [!notation]
> - $T_h$ — absolute scaled time of arrival number $h$, with $T_0=0$.
> - $h$ — number of arrivals or index of the current arrival.
> - $r^{[h]}$ — four label residuals used by the recursion after $h$ arrivals.
> - $D_h$ — half the mean squared residual prescribed after $h$ arrivals.
> - $\alpha$ — output coordinate of the rescaled neuron.
> - $v$ — input coordinates of the rescaled neuron.

## Derivation

The first switch uses the [[The first neuron on the tetrahedron leaves a nonzero residual|one-neuron limit]]. The other switches use the [[After two or more neurons grow on the tetrahedron the uncovered labels determine the loss|loss calculation for several neurons]]. The formula for the field follows by expanding the network velocity near zero, as in the first residual equation. Updating the field while keeping the states is essential because the surviving neurons move throughout each preceding interval.
