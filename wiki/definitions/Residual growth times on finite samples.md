---
type: definition
kind: quantity
summary: The blow-up times of separate cubic gradient equations, restarting surviving trajectories at a change in the label residual.
assumes: ["[[A fixed finite sample of real vectors]]", "[[Real-valued labels]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[A fixed finite sample of real vectors|fixed input vectors]] with [[Real-valued labels|scalar labels]]. For each neuron start a vector $q=(\alpha,v)$ at $\xi_j$, its unscaled starting weights with the output coordinate first. On the clock $\tau=\varepsilon^2 t$ run

$$\frac{\mathrm d q}{\mathrm d\tau}=\nabla G_r(q),\qquad
G_r(\alpha,v)=\frac{\alpha}{n}\sum_i r_i(v^\top x_i)^3.$$

Here $r$ is fixed during each stage. The **first growth time** $T_1$ is the earliest finite divergence of any of these trajectories with $r=y$. Remove that trajectory and keep the other trajectories at their states at $T_1$. For a supplied new residual $r^\star$, the **second growth time** $T_2(r^\star)$ is the absolute time of the next divergence, running with $r=r^\star$. A time is infinite if no trajectory diverges. A finite winner must be unique to define the next stage.

The equations depend on the weighted third moment $\sum_i r_i x_i^{\otimes3}/n$ alone, where the tensor power uses three copies of the vector. The residual supplied after the first event is extra information. In particular, this definition prescribes no rule for fitting a neuron from its limiting direction.

> [!notation]
> - $q$, $\alpha$, $v$ — rescaled neuron, its output coordinate and its input vector.
> - $\xi_j$, $\varepsilon$ — unscaled starting vector of neuron $j$ and common initialization scale.
> - $\tau$ — scaled time.
> - $G_r$, $r$ — quartic growth potential and prescribed residual, with $r^\star$ the residual for the second stage.
> - $T$ — absolute growth time, indexed by arrival.

## Derivation

Take a bias-free sum of neurons under half mean squared error and gradient flow. For either $\varphi(z)=z^3$ or $\varphi(z)=z^2\tanh z$ the activation has cubic leading term and the derivative has leading term $3z^2$. For a physical neuron $\varepsilon q$, the two velocities are the sample averages of the residual times the activation and of the residual times the output weight times the activation derivative times the input. Dividing by $\varepsilon^3$ converts both to the displayed scaled equation up to $O(\varepsilon^2)$ on bounded balls for bounded residuals. Contracting the moment tensor with three copies of $v$ gives the cubic factor of the potential.

> [!notation]
> - $z$ — scalar activation argument.

## Remarks

This extends the growth equations of the [[Residual growth on a deformed tetrahedron|centered four-input calculation]]. On general samples, even the first winner's limiting direction can [[The first growth direction can lose the coordinate that decides whether a second neuron grows|discard a coordinate that affects the next residual]].
