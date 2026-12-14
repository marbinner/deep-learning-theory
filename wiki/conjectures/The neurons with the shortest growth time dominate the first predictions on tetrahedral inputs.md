---
type: conjecture
summary: On four tetrahedral inputs with equal labels, the neurons predicted to grow first share the initial output of a two-layer network equally as the initialization scale vanishes.
status: open
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Which neurons produce the first appreciable predictions? On [[Tetrahedral inputs with unit labels|four tetrahedral inputs with label one]], the conjecture is that the neurons with the shortest [[Growth time of a neuron on tetrahedral inputs|growth time]] share that role equally.

Take a bias-free [[Two-layer network with an output scale|two-layer network]] with output scale one and fixed width $m$,

$$f(x)=\sum_{j=1}^m a_j \varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z.$$

Train both layers by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]]. Start neuron $j$ at $(a_j,w_j)=\varepsilon \xi_j$ with $\xi_j\in\mathbb{R}^4$ fixed, all entries nonzero and just one entry of smallest absolute value. Let $J$ contain all indices attaining $\min_j T(\xi_j)$. Let $t_\varepsilon$ be the first time that $\max_i |f(x_i)|=\varepsilon^2$. Measure each neuron's contribution by the norm of its four predictions, with $v_j=(a_j\varphi(w_j^\top x_i))_{i=1}^4$.

For all sufficiently small $\varepsilon>0$ this time exists. As $\varepsilon\to 0$, at that time,

$$\varepsilon^2 t_\varepsilon\to\min_j T(\xi_j),\qquad
\frac{\lVert v_j\rVert}{\sum_k\lVert v_k\rVert}\to\frac{\mathbf{1}\{j\in J\}}{|J|}.$$

For each $j\in J$, take the signs of $\xi_j$ and, if their product is negative, flip the sign of the smallest absolute entry. The direction $w_j/\lVert w_j\rVert$ tends to the last three of these signs divided by $\sqrt{3}$.

> [!notation]
> - $a_j$ — the output weight of neuron $j$.
> - $z$ — the scalar argument of the activation.
> - $\varepsilon$ — the positive scale of the initialization.
> - $J$ — indices of neurons that attain the least growth time.
> - $v_j$ — the four predictions of neuron $j$ before summing across neurons.

## Evidence

On the tetrahedron the average of $(w^\top x)^3$ is $2w_1w_2w_3/\sqrt{3}$, where the subscripts here index the three coordinates. This is the cubic form in [[At leading order an activation of multiplicity three or more can condense onto more than twice its multiplicity orientations|the leading-order calculation of the eight directions]]. With $\varphi(z)=z^3+O(z^5)$, replacing each residual by $-1$, dividing the parameters by $\varepsilon$ and using time $\tau=\varepsilon^2 t$ gives the equation defining $T$. The output weight supplies the fourth factor in the product whose gradient drives the neuron.

In this approximation the differences of the four squared coordinates are constant. Only the smallest absolute coordinate can change sign. Near divergence all four magnitudes therefore become equal to leading order, with a common scale proportional to the inverse square root of the time remaining. The earliest neurons reach parameter size of order $\sqrt{\varepsilon}$ together while the others are still of order $\varepsilon$. A neuron of the former size contributes at order $\varepsilon^2$. The limiting sign patterns permute the four predictions, so their norms agree to leading order.

The unresolved step is to control the approximation all the way to the first crossing. In particular, when the growth times tie, the Taylor remainder and the changing residuals could separate the neurons on the scale of the time remaining. A numerical test should include ties. Multiplying each $\xi_j$ by $\sqrt{T(\xi_j)}$ makes all growth times equal to one without turning any neuron.

The threshold tends to zero with the initialization. The conjecture makes no prediction about the shares at a fixed output threshold or under [[Adam]].
