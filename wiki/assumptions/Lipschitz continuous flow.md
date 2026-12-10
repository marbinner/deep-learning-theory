---
type: assumption
summary: The vector field of the flow is Lipschitz in the state and continuous in time, so that the initial value problem has a unique solution.
axis: architecture
source: "[[chen2018neuronal]]"
locator: "Section 6, Uniqueness"
review: draft
---

The vector field $f$ of the flow

$$\frac{\mathrm{d}h(t)}{\mathrm{d}t} = f(h(t), t, \theta)$$

is uniformly Lipschitz continuous in $h$ and continuous in $t$: there is a constant $C$ with

$$\lVert f(h, t, \theta) - f(h', t, \theta) \rVert \le C \lVert h - h' \rVert$$

for all states $h, h'$ and all times $t$. By Picard's existence theorem the initial value problem with any initial state then has a solution that exists and is unique, so the flow is a well-defined map from the input state to the output state, and the network computes one function of its input.

> [!notation]
> - $h$ — the state of the network or of its flow: $h_t$ at layer $t$, $h(t)$ at time $t$, with $h_0$ and $h(0)$ the input and $h_L$ and $h(T)$ the output; $h'$ a second state.
> - $C$ — the Lipschitz constant of the vector field in the state.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.

```quote
When do continuous dynamics have a unique solution? Picard’s existence theorem (Coddington and Levinson, 1955) states that the solution to an initial value problem exists and is unique if the differential equation is uniformly Lipschitz continuous in $\mathbf{z}$ and continuous in $t$. This theorem holds for our model if the neural network has finite weights and uses Lipschitz nonlinearities, such as tanh or relu.
```

## Remarks

- The source states the condition for its variable `$\mathbf{z}$`; here it is the state $h$ of [[Euler-residual network]], and the constant $C$ is named here because the diffusion limit below needs a bound on the increments of the field.
- A network with finite weights and a Lipschitz nonlinearity such as tanh or relu satisfies the condition, as the source says. The composition of the layers of the field is then Lipschitz, with a constant the product of the constants of the layers: this is an observation of this wiki, not a statement of the source, and it is kept only because the flow limit below states the condition; no paper makes it.
- The condition is what makes the instantaneous change of variables formula of Theorem 1 of [[chen2018neuronal]] hold. The diffusion limit of [[peluchetti2019infinitely]] needs no such condition on its field: it replaces it by moment conditions on the parameter distributions and activations and by the existence, weak uniqueness and non-explosiveness of the weak solution of the limiting stochastic differential equation (Theorem 2.1 of that paper). The flow limit assumes the condition through its statement; the diffusion limit does not.