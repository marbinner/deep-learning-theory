---
type: definition
kind: object
summary: A network that applies the same transition to a hidden state at every step of a sequence, so that the state carries information from earlier steps.
axis: architecture
source: "[[pascanu2013difficulty]]"
locator: "Section 1.1, Eqs. (1) and (2)"
review: draft
---

A **recurrent network** acts on a sequence of inputs $x_1, \dots, x_T$ and keeps a hidden state $h_\tau \in \mathbb{R}^m$ that it updates at every step with the same map,

$$h_\tau = \varphi(A h_{\tau-1} + U x_\tau + b),$$

and a loss at step $\tau$ reads the state $h_\tau$; the source fixes no output map. Here $A \in \mathbb{R}^{m \times m}$ is the recurrent weight matrix, $U \in \mathbb{R}^{m \times d}$ the input weight matrix, $b \in \mathbb{R}^m$ the bias and $\varphi$ the activation, applied entrywise. The same $A$, $U$ and $b$ are used at every step: the parameters are shared across time. The initial state $h_0$ is provided by the user, set to zero or learned; this page takes $h_0 = 0$ unless a result says otherwise.

> [!notation]
> - $\tau$ — the step of the sequence, from $1$ to $T$.
> - $T$ — the length of the input sequence.
> - $h_\tau$ — the hidden state after step $\tau$; $h_0$ is the initial state.
> - $A$ — the recurrent weight matrix, in $\mathbb{R}^{m \times m}$.
> - $U$ — the input weight matrix, in $\mathbb{R}^{m \times d}$.

```quote
A generic recurrent neural network, with input $\mathbf{u}_{t}$ and state $\mathbf{x}_{t}$ for time step $t$, is given by equation (1). [...] $\mathbf{x}_{t}=F(\mathbf{x}_{t-1},\mathbf{u}_{t},\theta)$ [...] The parameters of the model are given by the recurrent weight matrix $\mathbf{W}_{rec}$, the biases $\mathbf{b}$ and input weight matrix $\mathbf{W}_{in}$, collected in $\theta$ for the general case. $\mathbf{x}_{0}$ is provided by the user, set to zero or learned, and $\sigma$ is an element-wise function (usually the tanh or sigmoid).
```

## Remarks

- The source writes the recurrence as `x_t = W_rec σ(x_{t-1}) + W_in u_t + b` and notes that it is equivalent to the more widely known `x_t = σ(W_rec x_{t-1} + W_in u_t + b)` (Section 1.1). This note writes the second form, with the activation applied after the sum, and calls the state $h_\tau$, the input $x_\tau$, the recurrent matrix $A$, the input matrix $U$ and the activation $\varphi$; the source writes `u` for the input, `x` for the state, `W_rec` and `W_in` for the two matrices and `σ` for the activation.
- The recurrent matrix is written $A$ and not $W$, because the wiki uses $W^{(l)}$ for the weight matrix of a layer of a feed-forward network. A recurrent network has no layers in that sense: it applies one matrix at every step.
- The source fixes no output map: at each step a loss reads the state. A network that reads the state with a linear map is the same recurrence with an output map added, and the results on this page are about the state and its gradient, so they do not depend on that map.
- The initial state is part of the setup: the source leaves it to the user, set to zero or learned. This page takes it at zero; a learned or input-dependent initial state changes the first step and adds parameters, and the gradient results below do not depend on it.
- A *gated* recurrent network, such as an LSTM or a GRU, replaces the update with one that has learned gates. It is a different architecture, and the results on this page are stated for the recurrence above unless they say otherwise.
