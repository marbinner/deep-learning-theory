---
type: definition
kind: procedure
summary: The gradients of a loss whose input is an ODE solver's output, computed by solving an augmented ODE backwards in time, without backpropagating through the operations of the solver.
axis: algorithm
source: "[[chen2018neuronal]]"
locator: "Section 2, Eqs. (4) and (5)"
review: draft
---

The **adjoint sensitivity method** computes the gradient of a scalar loss $L$ of the output of an [[ODE network]], from the initial state to the terminal state of the flow

$$\frac{\mathrm{d}h(t)}{\mathrm{d}t} = f(h(t), t, \theta), \qquad h(0) = h_0,$$

with respect to the state at the initial time and with respect to every parameter, by solving a second, augmented ordinary differential equation backwards in time and without access to the internal operations of the solver. Its state is the triple of the flow's state $h(t)$, the **adjoint** $a(t)$ — the gradient of the loss with respect to the state at time $t$ — and an accumulator for the parameter gradient; the augmented dynamics run from the terminal time $T$ backwards to $0$:

$$\frac{\mathrm{d}a(t)}{\mathrm{d}t} = -a(t)^\top \frac{\partial f(h(t), t, \theta)}{\partial h}, \qquad \frac{\mathrm{d}}{\mathrm{d}t}\frac{\mathrm{d}L}{\mathrm{d}\theta} = -a(t)^\top \frac{\partial f(h(t), t, \theta)}{\partial \theta},$$

with $a(T) = \frac{\partial L}{\partial h(T)}$ given by the loss and the accumulator starting at zero. The state $h(t)$ needed along the backwards trajectory is recomputed backwards in time together with the adjoint, starting from its final value. The two vector-Jacobian products are evaluated by automatic differentiation at a time cost similar to that of evaluating $f$, and all three integrals are computed in a single call to the solver. The method scales linearly with the problem size and costs memory that does not grow with the number of layers, because no intermediate quantity of the forward pass is stored.

> [!notation]
> - $a(t)$ — the adjoint: the gradient of the loss with respect to the state of the flow at time $t$, $a(t) = \frac{\partial L}{\partial h(t)}$.
> - $h$ — the state of the network or of its flow: $h_t$ at layer $t$, $h(t)$ at time $t$, with $h_0$ and $h(0)$ the input and $h_L$ and $h(T)$ the output; $h'$ a second state.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.

```quote
We treat the ODE solver as a black box, and compute gradients using the adjoint sensitivity method (Pontryagin et al., 1962). [...] This quantity is called the adjoint $\mathbf{a}(t)=\nicefrac{{\partial{L}}}{{\partial\mathbf{z}(t)}}$. Its dynamics are given by another ODE, which can be thought of as the instantaneous analog of the chain rule: [...] Computing the gradients with respect to the parameters $\theta$ requires evaluating a third integral, which depends on both $\mathbf{z}(t)$ and $\mathbf{a}(t)$: [...] The vector-Jacobian products $\mathbf{a}(t)^{T}\frac{\partial f}{\partial\mathbf{z}}$ and $\mathbf{a}(t)^{T}\frac{\partial f}{\partial\theta}$ in (4) and (5) can be efficiently evaluated by automatic differentiation, at a time cost similar to that of evaluating $f$. All integrals for solving $\mathbf{z}$, $\mathbf{a}$ and $\frac{\partial L}{\partial\theta}$ can be computed in a single call to an ODE solver, which concatenates the original state, the adjoint, and the other partial derivatives into a single vector.
```

## Remarks

- The source writes the state as `z(t)`, the times as `t_0` and `t_1` and the adjoint as `a(t)`; this note writes the state $h(t)$, as [[ODE network]] does, and the times $0$ and $T$. The source's Algorithm 1 is the augmented dynamics written as code.
- The method applies to every solver, because the solver is treated as a black box (Section 2). When the loss depends on the state at intermediate times, the reverse-mode derivative breaks into a sequence of separate solves, one between each consecutive pair of output times, and the adjoint is adjusted at each observation (Section 2, Figure 2).
- The memory saving is the reason the method matters for an [[ODE network]]: backpropagating through the operations of the solver stores every intermediate quantity of the forward pass, at a cost that grows with the number of solver evaluations, while the adjoint stores only the augmented state. The trade is computation for memory: the backward pass is a second solve. On the source's MNIST experiment the backward pass needs a median of about $0.8$ of the forward evaluations, for tolerances between $10^{-5}$ and $10^{-1}$ (Section 3, Figure 3c, corrected in version 6 of the paper).
- [[kidger2020neural]] apply the same method to a neural controlled differential equation across observations, where the data enters through the driver of the equation rather than through a jump of the state, so that the backwards solve is never interrupted by an observation (Section 3.4).
- The use of the adjoint method for training continuous-time neural networks was proposed before this paper, by LeCun et al. (1988) and Pearlmutter (1995), though not demonstrated practically (Section 7, "Related Work").