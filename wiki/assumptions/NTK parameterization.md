---
type: assumption
aliases: [NTK parametrization]
summary: Weights and biases are initialized independently from a normal distribution, each weight matrix is divided by the square root of its input width, and the learning rate does not depend on the width.
axis: initialization
source: "[[jacot2018neural]]"
locator: "Section 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A fully connected network of depth $L$ has weight matrices $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$ and biases $b^{(l)} \in \mathbb{R}^{m_l}$, with every entry drawn independently from $\mathcal{N}(0, 1)$ at initialization. Each weight matrix enters the network divided by the square root of the width of its input layer, so that

$$f(x; \theta) = \frac{1}{\sqrt{m_{L-1}}} W^{(L)} \varphi\Bigl( \cdots \varphi\Bigl( \frac{1}{\sqrt{m_0}} W^{(1)} x + \beta\, b^{(1)} \Bigr) \cdots \Bigr) + \beta\, b^{(L)},$$

and the learning rate $\eta$ is held fixed as the widths grow.

> [!notation]
> - $\beta$ — the scale of the bias: the bias of each unit has variance $\beta^2$.

## Remarks

- The source writes `\beta` for the scale of the bias and takes $\beta = 0.1$ in its experiments; setting $\beta = 1$ gives the standard bias of variance one.
- The source's `n_\ell` is this wiki's $m_\ell$, and its layer $0$ is the input.
- [[lee2019wide]] call this the NTK parameterization and note that it normalizes the backward pass as well as the forward pass. They show that its predictions and training dynamics are those of a standard parameterization up to a width-dependent scaling of the learning rate for each parameter tensor.
