---
type: result
summary: From a vanishing initialization, gradient flow on a two-layer ReLU network with orthonormal inputs follows a jump process between saddles, and each jump switches on one unit that fits all its examples.
rigor: proved
kind: theorem
provenance: published
source: "[[town2026mildly]]"
locator: "Theorem 2, with Algorithm 1 and Proposition 2"
assumes: ["[[Orthogonal unit training inputs]]", "[[Two-layer ReLU network with an unnormalized readout]]", "[[ReLU units start balanced with random directions and signs at a vanishing scale]]", "[[The initial activation patterns of the ReLU units cover the sample and are distinct]]", "[[A ReLU unit that turns off on a training input stays off]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Fixed finite width]]"]
uses: ["[[Jump process of a two-layer ReLU network on orthonormal data]]"]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Train a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network with an unnormalized readout]] of fixed width by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss]], $\frac{1}{2n} \sum_i (f(x_i;\theta) - y_i)^2$, on training inputs that are [[Orthogonal unit training inputs|orthogonal unit vectors]]. Suppose that:

- the units [[ReLU units start balanced with random directions and signs at a vanishing scale|start balanced, with random directions and signs, at a scale]] $\alpha$;
- [[The initial activation patterns of the ReLU units cover the sample and are distinct|their activation patterns at the start cover the sample and are distinct]];
- [[A ReLU unit that turns off on a training input stays off|a unit that turns off on a training input stays off]].

Write $\theta^{\alpha}(t)$ for the parameters at time $t$ and $\tilde\theta^{\alpha}(t) = \theta^{\alpha}(t \log(1/\alpha))$ for the same trajectory in the time counted in units of $\log(1/\alpha)$. Then, as $\alpha \to 0$, $\tilde\theta^{\alpha}$ converges to the [[Jump process of a two-layer ReLU network on orthonormal data|jump process]] $\bar\theta$ of the network and the data, uniformly on every compact set of times that contains none of the jump times $0 = t_0 < t_1 < \dots < t_J$.

Each jump switches on one unit, which then fits all the examples that it can fit and does not move again, and each jump but the last leads from one saddle of the loss to the next. The last one ends at a global minimum, where the training loss is zero. The theorem covers the whole of training: all $J$ stages, up to any fixed time in units of $\log(1/\alpha)$.

```quote
Under Assumptions 1, 3, 2 and 4, as the initialization scale $\alpha$ tends to $0$, the accelerated flow $\widetilde{\theta}^{\alpha}$ converges to $\theta^{\circ}$, uniformly on every compact subset of $\mathbb{R}_{\geq 0}\setminus\{t_{0},t_{1},\dots,t_{p}\}$, where $\theta^{\circ}$ and $(t_{0},t_{1},\dots,t_{p})$ are respectively the limit process and jump times defined in algorithm 1. [...] As each saddle increases the rank of the network by one from the previous saddle, this result shows an example of incremental feature learning.
```

> [!notation]
> - $J$ — the number of jumps.

## Proof

In the source, Appendix D, by induction over the saddles. Between two jumps every unit that is off turns quickly to the direction of its pull and grows at the rate of the length of the pull, while the network hardly changes. When the first of these units reaches a norm of order one it fits its examples in a time that vanishes on the scale $\log(1/\alpha)$. The remaining units then turn to their new pulls.

## Remarks

- The order of the units is set by the labels and by the draw of the initial directions together. The unit that is switched on first is the one with the largest $\lVert G_{0,j} \rVert$, that is, with the largest norm of the vector of the labels that it can fit. At the later jumps the head start that each unit has gained counts too.
- The theorem gives no rate in $\alpha$, and its limit is taken with the sample and the width fixed. The number of steps of gradient descent that a jump takes is not given.
- For large widths, of order $2^n$, there is with high probability one unit that fits all positive labels and one that fits all negative ones, and two jumps are left (Sections 4 and 5). In the range that the source treats, a unit fits about half of what is left, and several units are needed.
- The analogue for a network that is linear in its input is [[Saddle-to-saddle dynamics in a diagonal linear network]]. There a coordinate can be switched off again, and here a unit that is on stays as it is.
- The source writes the output weights as `a_j`, the process as `\theta^{\circ}` and the number of jumps as `p`.
