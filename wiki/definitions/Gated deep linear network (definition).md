---
type: definition
kind: object
summary: A deep linear network whose dendritic pathways are multiplied by fixed input-dependent gates shared across all neurons and layers; its output is linear in an effective input but not jointly linear in its weights.
axis: architecture
source: "[[li2022globally]]"
locator: "Section 2, Eq. (1)"
models: ["[[Gated deep linear network]]"]
review: draft
---

A **gated deep linear network**, or **globally gated deep linear network**, of depth $L$ is a feedforward network with $L-1$ hidden layers of width $m$, input dimension $d$ and a scalar output, in which every neuron after the first hidden layer reads $M$ dendritic branches and branch $k$ is multiplied by a fixed input-dependent gating function $g_k(x)$ shared across all neurons and layers. The first hidden layer is an ungated linear layer, $h^{(1)} = W^{(1)}x/\sqrt{d}$; each later hidden layer $l$ has its own weight matrix $W^{(l),k}$ on branch $k$, and the output reads the last hidden layer with readout weights $a_{k,i}$:

$$f(x)=\frac{1}{\sqrt{mM}}\sum_{i=1}^{m}\sum_{k=1}^{M} a_{k,i}\, h^{(L-1)}_i\, g_k(x),$$

with the hidden-layer recursion and normalizations of Eq. (1) of [[li2022globally]], quoted below. The gates $g_k$ are fixed during training; only the weights $W$ and readout $a$ are learned. Given the gates, the output is linear in the effective input whose coordinates are products of gates with the input coordinates, and its effective weights are functions of the branching weights and readout. The output is not jointly linear in the learned weights because weights at different layers multiply, and the multiplicative coupling of weights and gates makes learning in the network highly nonlinear; the function is nonlinear in the input because the effective input contains input-dependent gates.

```quote
In GGDLNs, the network input-output relation is defined as follows,

$$f({\bf x})=\frac{1}{\sqrt{NM}}\sum_{i=1}^{N}\sum_{m=1}^{M}a_{m,i}x_{L,i}g_{m}({\bf x}),\ x_{l,i}=\begin{cases}\frac{1}{\sqrt{N_{0}M}}\sum_{j=1}^{N_{0}}\sum_{m=1}^{M}W_{l,ij}^{m}g_{m}({\bf x})x_{l-1,j}&l>1\\
\frac{1}{\sqrt{N_{0}}}\sum_{j=1}^{N_{0}}W_{l,ij}x_{l-1,j}&l=1\end{cases}$$

(1)

where ${\bf x}_{0}={\bf x}$ is the input, $N$ is the hidden layer
width, $M$ is the number of gating units in each layer, and $N_{0}$
is the input dimension. Each neuron in every layer has $M$ dendrites,
each with an input-dependent global gating $g_{m}({\bf x})$ shared
across all neurons. The $m$-th dendritic branch of neuron $i$ in
the $L$-th hidden layer connects to neurons in the previous layer
with a dendrite-specific weight vector ${\bf W}_{L,i}^{m}$ (or with
readout weight vector ${\bf a}_{m}$ for the output neuron), as shown
in Fig.1 (a). Note that although
the gatings are fixed during learning, changes in the weights affect
how these gatings act on the hidden layer activations, and it is
interesting to understand how the learned task interacts with these
gating operations. Since adding gatings at the input layer is equivalent
to expanding the input dimension and replacing $x_{j}$ by $x_{j}g_{m}({\bf x})$,
and learning does not affect how the gatings interact with the input,
we do not add gatings at the input layer for simplicity.
```

> [!notation]
> - $M$ — the number of gating units of the network.
> - $g_k$ — the $k$-th gating function of the input; the source writes it `g_m`.
> - $h^{(l)}$ — the vector of activations of hidden layer $l$, in $\mathbb{R}^m$.
> - $a_{k,i}$ — the readout weight from branch $k$ of hidden unit $i$ to the scalar output.

## Remarks

- The source writes the hidden width as `N`, the input dimension as `N_0`, and counts hidden layers with its `L`. The wiki counts the output layer and not the input in the depth $L$, so the source's hidden layers are the wiki's $L-1$; the source's last hidden activation `x_{L,i}` is written $h^{(L-1)}_i$ here, and its gate index `m` is written $k$ because $m$ is the wiki's width.
- There is no gating at the input layer by construction of the source: gatings there would only expand the input dimension, replacing $x_j$ by $x_j g_k(x)$, so the source leaves them out.
- The gating units are shared across layers as well as across neurons in a layer (Section 2, Memory Capacity), which is what makes the number of effective inputs a binomial coefficient in $M$ and the depth.
