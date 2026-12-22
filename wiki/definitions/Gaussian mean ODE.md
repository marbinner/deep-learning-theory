---
type: definition
kind: object
aliases: [Mean ODE, Neural mean ODE]
summary: The model that a residual network of two-layer blocks approaches as it grows, an ordinary differential equation in the depth whose velocity is an average over neurons with Gaussian initial weights.
axis: architecture
source: "[[chaintron2026infinite]]"
locator: "Section 1.2, Eqs. (3)-(5); Section 2.1, Eqs. (13) and (15)"
review: draft
---

A **mean ODE** turns an input $x$ into an output by moving a hidden state $h$ through a continuous depth $s\in[0,1]$,

$$h(0,x)=W_{\mathrm{in}}\,x,\qquad \partial_s h(s,x)=\mathbb{E}\bigl[v(s)\,\varphi\bigl(u(s)^\top h(s,x)\bigr)\bigr],\qquad f(x)=W_{\mathrm{out}}^\top\,h(1,x) .$$

The pair $(u(s),v(s))$ is the pair of weight vectors of one random neuron at depth $s$, and the expectation is over this neuron alone. The hidden state of a given input is therefore not random. The trainable parameters are the two embeddings $W_{\mathrm{in}}$ and $W_{\mathrm{out}}$ and the random vectors $u(s)$ and $v(s)$.

A **Gaussian mean ODE** is a mean ODE whose weights are Gaussian at initialization: $u$ and $v$ are independent and centred, with covariance $\sigma_u^2 I$ and $\sigma_v^2 I$ on the space of the hidden state. That space may have infinitely many dimensions. If the input has $d$ entries and the output has $c$ entries, the dimension $d+c$ is enough. For the limit of networks whose two embeddings start as independent Gaussian matrices, with entries of variance one over the hidden dimension, $W_{\mathrm{in}}$ and $W_{\mathrm{out}}$ then start as the inclusions of the first $d$ and of the last $c$ coordinates.

> [!notation]
> - $h$ — the hidden state, as a function of the depth and of the input; $h(s,x)$ its value.
> - $s$ — the continuous depth, from $0$ at the input to $1$ at the output.
> - $W_{\mathrm{in}}$ — the input embedding, a matrix that maps the input to the first hidden state.
> - $W_{\mathrm{out}}$ — the output embedding, a matrix whose transpose reads the output from the last hidden state.
> - $u$ — the input weights of a random neuron, a vector of the dimension of the hidden state; $u(s)$ at depth $s$.
> - $v$ — the output weights of a random neuron, a vector of the dimension of the hidden state; $v(s)$ at depth $s$.
> - $c$ — the number of entries of the output.

```quote
This remark is the starting point of our analysis: we show that the the limit model is exactly a Mean ODE (3) in dimension $r=d_{\mathrm{in}}+d_{\mathrm{out}}$ with the Gaussian initial internal weights (4).
```

## Remarks

- The source writes the activation as `ρ`, the input and output dimensions as `d_in` and `d_out`, and their sum as `r`.
- One pair of initial vectors serves all depths, because only the law of the weights at a given depth enters the equations (Section 2.1 of the source). After training, $u(s)$ and $v(s)$ are the initial vectors plus learned changes that depend on $s$ and on the neuron.
- Training is gradient descent on the risk of this model. The gradient is taken with respect to the squared norm that averages over the neurons and the depth (Section 2.2 of the source).
- The source calls the model a mean ODE and not a mean-field ODE to stress how it arises: the average over neurons comes from adding up many layers, and a single layer of the network need not be close to it ([[Averaging over depth brings a trained residual network close to its mean ODE at any block width]]).
- An [[ODE network]] has a fixed vector field with finitely many parameters. A mean ODE has a distribution of neurons at each depth.
