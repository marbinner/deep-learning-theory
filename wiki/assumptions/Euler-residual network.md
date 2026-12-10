---
type: assumption
summary: A network whose layers are the steps of one explicit Euler scheme, each block adding a residual function of the state scaled by a step size that falls with the depth.
axis: architecture
source: "[[chen2018neuronal]]"
locator: "Section 1, Eqs. (1) and (2)"
review: draft
---

A network of $L$ layers with a state $h_t \in \mathbb{R}^D$ at layer $t$ is an **Euler-residual network** when its layers follow the recursion

$$h_{t+1} = h_t + \Delta t\, f(h_t, t, \theta_t), \qquad t = 0, \dots, L-1,$$

with a fixed terminal time $T > 0$, a step size $\Delta t = T/L$, a vector field $f$ specified by a neural network, and $\theta_t$ the parameters of layer $t$. The input is $h_0$ and the output is $h_L$. Every layer is one step of the explicit Euler scheme applied to the ordinary differential equation

$$\frac{\mathrm{d}h(t)}{\mathrm{d}t} = f(h(t), t, \theta),$$

so that as $L \to \infty$ the layers of the network trace the solution of that initial value problem at the times $0, \Delta t, \dots, T$.

> [!notation]
> - $h$ — the state of the network or of its flow: $h_t$ at layer $t$, $h(t)$ at time $t$, with $h_0$ and $h(0)$ the input and $h_L$ and $h(T)$ the output; $h'$ a second state.
> - $\Delta t$ — the step size of the Euler scheme, the terminal time divided by the number of layers.
> - $D$ — the width of the state: every $h_t$ lies in $\mathbb{R}^D$.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.

```quote
What happens as we add more layers and take smaller steps? [...] Starting from the input layer $\mathbf{h}(0)$, we can define the output layer $\mathbf{h}(T)$ to be the solution to this ODE initial value problem at some time $T$. This value can be computed by a black-box differential equation solver, which evaluates the hidden unit dynamics $f$ wherever necessary to determine the solution with the desired accuracy.
```

## Remarks

- The source writes the recursion as `$\mathbf{h}_{t+1}=\mathbf{h}_{t}+f(\mathbf{h}_{t},\theta_{t})$` with the step size absorbed into $f$, and $t$ running over $\{0 \dots T\}$; here the step size $\Delta t$ is written out so that the continuum limit is visible in it, as [[lu2018beyond]] writes it.
- The vector field may depend on the layer index $t$ through $\theta$ (the source calls this time-dependent dynamics, Section 4); the definition above allows it.
- The residual connection of [[Residual connection]] is one step of this scheme with $\Delta t = 1$: a block computes its output as the input plus a residual function of the input, which is the Euler step for the field that maps a state to the residual function of the block at unit step. The limit this page takes is what happens when the unit step is shrunk by adding more layers at a fixed terminal time.
- [[lu2018beyond]] read the same recursion as the forward Euler scheme and extended it to other schemes: PolyNet approximates the backward Euler scheme, FractalNet a second-order Runge-Kutta scheme and RevNet a forward Euler scheme for a coupled system (Section 2.1, Table 1). The definition here keeps the single scheme the two limit theorems below are stated for.