---
type: definition
kind: property
summary: A network whose output at layer $L$ is the solution at a fixed time of an ordinary differential equation, evaluated by a solver rather than by a sequence of layers.
axis: architecture
source: "[[chen2018neuronal]]"
locator: "Section 1, Eq. (2)"
review: draft
---

A network is an **ODE network** (or neural ODE) when its output is the solution at a fixed time $T$ of the initial value problem

$$\frac{\mathrm{d}h(t)}{\mathrm{d}t} = f(h(t), t, \theta), \qquad h(0) = h_0,$$

with the vector field $f$ specified by a neural network and the solution computed by a black-box differential equation solver, which evaluates $f$ wherever it needs to in order to reach the requested accuracy. The number of layers of such a network is not fixed by its architecture: the solver decides how many evaluations of $f$ the input needs, and the source says that "it's not clear how to define the 'depth' of an ODE solution", proposing the number of function evaluations as the related quantity (Section 3, "Network Depth").

> [!notation]
> - $h(t)$ — the state of the network at time $t$; $h(0)$ is the input and $h(T)$ the output.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.

```quote
Instead of specifying a discrete sequence of hidden layers, we parameterize the derivative of the hidden state using a neural network. The output of the network is computed using a black-box differential equation solver. These continuous-depth models have constant memory cost, adapt their evaluation strategy to each input, and can explicitly trade numerical precision for speed.
```

## Remarks

- The ODE network is the model of [[chen2018neuronal]]: the solver replaces the sequence of layers, and the gradient of the loss with respect to $\theta$ is computed by the adjoint sensitivity method, an augmented ordinary differential equation solved backwards in time, at a cost linear in the problem size and without backpropagating through the operations of the solver (Section 2, Algorithm 1).
- Training costs constant memory in the depth, because no intermediate quantity of the forward pass is stored, and the number of solver evaluations adapts to the input (Section 1). The source reports that the number of evaluations grows during training on its MNIST experiment (Section 3, "Network Depth").
- An [[Euler-residual network]] is the same dynamics with the solver replaced by the layers themselves: the recursion of the residual network is one explicit Euler step of the flow, and the ODE network is what the recursion becomes when the step is shrunk to zero and the flow is evaluated by a solver instead. The two are the two ends of the correspondence this framework studies.