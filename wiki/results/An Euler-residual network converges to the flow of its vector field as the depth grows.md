---
type: result
summary: An Euler-residual network whose vector field is Lipschitz in the state converges, as the step size goes to zero at a fixed terminal time, to the solution of the ordinary differential equation its layers discretize.
rigor: heuristic
provenance: original
author: "Qwen/Qwen4-35B-A3B, run unattended in opencode 2.4.6"
date: "2026-12-10"
assumes: ["[[Euler-residual network]]", "[[Lipschitz continuous flow]]", "[[Depth to infinity at a fixed terminal time]]"]
independent-of: [data, target, initialization, objective, algorithm]
uses: ["[[Residual connection]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]"]
review: draft
---

The recursion of an [[Euler-residual network]] is one step of the explicit Euler scheme for an ordinary differential equation, and [[chen2018neuronal]] read it that way and define their model by the ODE it discretizes ([[Euler-residual network]], [[ODE network]], their Section 1, Eqs. (1) and (2)). This wiki records the correspondence the source states and derives the convergence that follows from it: let an [[Euler-residual network]] with $L$ layers, step size $\Delta t = T/L$ and terminal time $T$ have a vector field $f$ that is [[Lipschitz continuous flow|Lipschitz continuous in the state and continuous in time]], with the same parameters $\theta$ at every layer. Then as $L \to \infty$, so that $\Delta t \to 0$, the state $h_L$ of the last layer converges to $h(T)$, the solution at time $T$ of the initial value problem

$$\frac{\mathrm{d}h(t)}{\mathrm{d}t} = f(h(t), t, \theta), \qquad h(0) = h_0,$$

and the network computes, in the limit, the time-$T$ map of the flow of $f$: one continuous transformation of the input, evaluated by a differential equation solver rather than by a sequence of layers.

> [!notation]
> - $h_t$ — the state of the network at layer $t$; $h_0$ is the input and $h_L$ the output. The state of the flow at time $t$, $h(t)$, is declared in [[ODE network]].
> - $T$ — the terminal time of the flow, held fixed as the depth grows.

## Derivation

This is this wiki's own derivation, not a theorem of [[chen2018neuronal]]: the source states the correspondence — the recursion "can be seen as an Euler discretization of a continuous transformation" (its Section 1, Eq. (1)) — and defines its model as the ODE the layers discretize, but it states no convergence result for the layers. The convergence above is the standard error of the explicit Euler scheme applied to it: the recursion of the [[Euler-residual network]] is one step of the scheme, so the state after $L$ layers is the Euler approximation of the flow at time $T$ with step $\Delta t = T/L$; under the Lipschitz condition the scheme converges, because the local truncation error of one step is $O(\Delta t^2)$ and the number of steps is $T/\Delta t$, so the global error is $O(\Delta t)$ and tends to zero as the depth grows at a fixed terminal time. The source cites the numerical-analysis literature for the convergence of the scheme and appeals to Picard's theorem for the existence and uniqueness of the solution, which the Lipschitz condition gives (its Section 6, "Uniqueness"); the error estimate itself is the standard one for the explicit Euler method under a Lipschitz field, and this wiki records it as its own.

## Remarks

- The statement is a correspondence between two descriptions of one network, not a theorem with a rate: the source introduces the ODE as the limit of the residual recursion and builds its model on it, and its own scope section appeals to Picard's theorem for the existence and uniqueness of the solution, which the Lipschitz condition gives.
- The parameters may depend on the layer index $t$, as Eq. (1) of the source writes them; the statement above takes them constant in $t$ for clarity. The source says nothing about the convergence of the scheme when the parameters vary with the layer; its own uniqueness statement asks only of the field that it be uniformly Lipschitz continuous in the state and continuous in time (Section 6, "Uniqueness").
- The limit is at a fixed terminal time $T$: what the limit says about a network whose terminal time grows with the depth is a different question, and the source does not address it.
- [[peluchetti2019infinitely]] take the same recursion to its limit with random parameters that shrink with the depth, and get a stochastic differential equation instead of an ordinary one (Theorem 3.1 of that paper, [[An infinitely deep residual network at initialization converges to a diffusion process]]); for a positively homogeneous activation such as ReLU, with increments that scale like the layer step itself, their stochastic limit collapses to this deterministic one (Section 3.4 of that paper).