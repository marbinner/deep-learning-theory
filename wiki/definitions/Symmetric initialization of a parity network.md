---
type: definition
kind: procedure
summary: "The symmetric initialization of a planted-parity two-layer network: paired hidden weights of opposite sign with a small non-zero bias on one of each pair, and paired output weights of opposite sign."
axis: initialization
source: "[[daniely2020learning]]"
locator: "Section 2"
review: draft
---

A [[Two-layer network (definition)|two-layer network]] of $2q$ neurons on $n_1$ input bits, trained to learn a planted parity, is initialized symmetrically so that its output is zero on every input, in pairs of $q$ neurons: for each $i \in [q]$, the hidden weight $v_i$ is drawn uniformly from $\{-1, 0, 1\}^{n_1}$ and $v_{q+i} = -v_i$; the biases are $c_i = \frac{1}{8 k_1}$ and $c_{q+i} = -c_i$; and the output weights $u_i$ are drawn uniformly from $[-\frac{n_1}{k_1}, \frac{n_1}{k_1}]$ with $u_{q+i} = -u_i$. Here $n_1$ is the number of input bits and $k_1$ the number of planted bits. This differs from the [[Symmetric initialization of a two-layer network]] of [[damian2022neural]], which pairs Gaussian hidden weights with zero bias.

```quote
We assume the network is initialized with a symmetric initialization: for every $i\in[q]$ initialize ${\mathbf{w}}^{(0)}_{i}\sim U(\{-1,0,1\}^{n})$ and then initialize ${\mathbf{w}}^{(0)}_{q+i}=-{\mathbf{w}}_{i}$, initialize $b^{(0)}_{i}=\frac{1}{8k}$ and $b^{(0)}_{q+i}=-\frac{1}{8k}$ and initialize $u^{(0)}_{i}\sim U([-\frac{n}{k},\frac{n}{k}])$ and $u^{(0)}_{q+i}=-u^{(0)}_{i}$.
```

> [!notation]
> - $n_1$ — the number of input bits of the planted-parity network. Here $n_1$ counts bits, not samples.
> - $k_1$ — the number of planted bits of the parity. Here $k_1$ is a count of bits, not an index.
> - $q$ — half the number of neurons of the network; the network has $2q$ neurons.
> - $v_i$ — the hidden weight of neuron $i$; $v_{q+i} = -v_i$ pairs each with its mirror.
> - $c_i$ — the bias of neuron $i$; the bias of the mirror pair is $-c_i$.
> - $u_i$ — the output weight of neuron $i$; $u_{q+i} = -u_i$ pairs each with its mirror.

## Remarks

- The symmetry makes the output of the network zero at initialization, as in [[Symmetric initialization of a two-layer network]]; what differs is the distribution: uniform hidden weights from $\{-1, 0, 1\}^{n_1}$ with a small non-zero bias $\frac{1}{8 k_1}$ on one of each pair, and uniform output weights, rather than Gaussian hidden weights with zero bias.
