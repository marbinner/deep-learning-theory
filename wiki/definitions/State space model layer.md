---
type: definition
kind: object
summary: "A sequence layer that carries a state vector through a linear recurrence whose gate and increment may depend on the input."
axis: architecture
source: "[[sarrof2024expressive]]"
locator: "Section 2.1, Eq. (1)"
review: draft
---

A **state space model layer** maps a sequence of inputs $x_1, \dots, x_T \in \mathbb{R}^d$ to a sequence of outputs $z_1, \dots, z_T \in \mathbb{R}^d$ through a state $h_t \in \mathbb{R}^d$ whose recurrence is

$$h_t = a_t \odot h_{t-1} + u_t, \qquad z_t = \psi(h_t, x_t),$$

where the gate $a_t$ and the increment $u_t$ are computed from $x_t$ by fixed maps, $\odot$ is the elementwise product, and the transform $\psi$ mixes the state with the input and may contain linear or gated-linear maps and a normalization. A model that stacks several such layers, with $x_t$ the output of the layer below, is a **state space model**. The source takes the input and the state to have the same dimension $d$; it calls a layer *time-invariant* when the gate does not depend on the input, and *nonnegative* when every entry of the gate is at least zero.

```quote
We define a single layer of a state space model as a map, at input length $T$,
[...]
given by the recurrence
[...]
where $\circ$ denotes elementwise product, and, for each $x_{t}\in\mathbb{R}^{d}$,
[...]
We allow $A,B$ to be arbitrary smooth maps.
```

> [!notation]
> - $T$ — the length of the input sequence.
> - $h_t$ — the state of the layer at position $t$.
> - $a_t$ — the gate at position $t$: the vector that multiplies the previous state entrywise.
> - $u_t$ — the increment at position $t$: the vector added to the gated state.
> - $z_t$ — the output of the layer at position $t$.
> - $\psi$ — the transform that mixes the state at position $t$ with the input $x_t$.

## Remarks

- The source writes the gate as `A(x_t)` and the increment as `B(x_t)`, and writes the elementwise product as `\circ`; this note writes them $a_t$ and $u_t$ and the product $\odot$, because this wiki uses the letters of the source for other things.
- Mamba's transition matrix is diagonal, so it is the case in which the gate is a vector; S4 and RetNet are time-invariant, while Mamba, Griffin, GLA and HGRN are not (Section 2.1 and Appendix A).
- A local convolution can be simulated by such a layer and adds no expressive power (Remark B.19 of the source).
