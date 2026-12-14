---
type: definition
kind: quantity
summary: A forecast for when a second neuron grows, obtained by changing the four weights in a cubic gradient field at the first growth time.
assumes: ["[[Tetrahedral inputs with unit labels]]"]
uses: ["[[Growth time of a neuron on tetrahedral inputs]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

On the [[Tetrahedral inputs with unit labels|tetrahedron]], give each neuron a starting vector $\xi_j$ of four nonzero entries with a unique smallest magnitude. Put the output weight first. Assume there are at least two neurons and a unique first one in order of [[Growth time of a neuron on tetrahedral inputs|growth time]].

Write $q=(\alpha,v)$ for a rescaled neuron. For a vector of label residuals $r$ use the equation

$$\frac{\mathrm{d}q}{\mathrm{d}\tau}=\nabla G_r(q),\qquad
G_r(\alpha,v)=\frac{\alpha}{4}\sum_{i=1}^4 r_i(v^\top x_i)^3.$$

1. Start each neuron at $\xi_j$ with all $r_i=1$. Stop at $T_1=\min_j T(\xi_j)$. For the first neuron, multiply its four initial signs. If the product is negative, reverse the sign of the smallest entry in magnitude. The last three resulting signs times the first sign, divided by $\sqrt{3}$, give a vertex. Number that vertex first in what follows.
2. Remove the first neuron. Keep each remaining state $\zeta_j=q_j(T_1)$ and continue the equation with $r=r^\star=(7,63,63,63)/61$.

The **residual growth time** of neuron $j$ is the absolute scaled time of its divergence in step two, or infinity if it stays finite on every bounded time interval. Write $T_2$ for the least of these times. The interval spent in step one counts towards $T_2$.

> [!notation]
> - $\alpha$ — the rescaled output weight of a neuron in the growth equation.
> - $v$ — its rescaled input weight vector.
> - $r$ — label minus prediction on the four vertices, with $r^\star$ the fixed residual in step two.
> - $G$ — the quartic potential for a given residual.
> - $T_1$ — first growth time, with $T_2$ the first residual growth time.
> - $\zeta_j$ — the rescaled state of a remaining neuron at the switch of residuals.

## Derivation

For $r_i=1$, expanding the cubes gives $G_r=c \alpha v_1 v_2 v_3$. This is the potential for the original growth equation. Its squared coordinates increase by a common amount once the sign product is positive. Only the smallest coordinate can change sign, as the [[Growth time of a neuron on tetrahedral inputs|integral for the growth time]] shows. This gives the vertex in step one.

For an activation $\varphi(z)=z^2\tanh z$, a physical neuron $\varepsilon q$ contributes $\varepsilon^4 \alpha(v^\top x_i)^3+O(\varepsilon^6)$ on bounded rescaled sets. Differentiating with respect to its physical parameters and averaging against the residual gives $\varepsilon^3\nabla G_r(q)+O(\varepsilon^5)$ for bounded residuals. Division by $\varepsilon^3$ changes to $q$ and $\tau=\varepsilon^2t$. Subtracting $(54,-2,-2,-2)/61$ from the labels gives the second residual. The [[The first neuron on the tetrahedron leaves a nonzero residual|first plateau calculation]] explains this choice.

> [!notation]
> - $\varepsilon$ — scale multiplying the starting parameters.
> - $z$ — scalar argument of the activation.
