---
type: assumption
summary: "A fully connected deep network has equal hidden widths, a linear output layer, and Gaussian weights and output readout scaled by inverse square roots of the layer widths."
axis: initialization
source: "[[huang2020dynamics]]"
locator: "Section 1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is a fully connected feed-forward network of depth $L$: layers $1,\ldots,L-1$ are hidden, each of width $m$, and layer $L$ is a scalar linear readout $f(x;\theta)=a^\top x^{(L-1)}$, with input dimension $d$. For $l=1,\ldots,L-1$ its hidden layers are

$$x^{(l)} = \frac{1}{\sqrt{m}}\, \varphi(W^{(l)} x^{(l-1)}),$$

with $W^{(1)} \in \mathbb{R}^{m \times d}$ and $W^{(l)} \in \mathbb{R}^{m \times m}$ for $l \ge 2$. The parameters are initialized as $W^{(l)}_{ij} \sim \mathcal{N}(0,\sigma_w^2)$ and $a_i \sim \mathcal{N}(0,\sigma_a^2)$ independently. The $1/\sqrt{m}$ factors correspond to the NTK scaling up to a width-dependent learning-rate rescaling.

```quote
The network has $d$ input nodes, and the input vector is given by $x\in{\mathbb{R}}^{d}$. For $1\leqslant\ell\leqslant H$, the $\ell$-th hidden layer has $m$ neurons. [...] $$x^{(\ell)}=\frac{1}{\sqrt{m}}\sigma(W^{(\ell)}x^{(\ell-1)}),\quad\ell=1,2,\cdots,H,$$ [...] We initialize the neural network with random Gaussian weights following the Xavier initialization scheme [18]. More precisely, we set the initial parameter vector $\theta_{0}$ as $W^{(\ell)}_{ij}\sim\mathcal{N}(0,\sigma^{2}_{w})$, $a_{i}\sim\mathcal{N}(0,\sigma_{a}^{2})$.
```

> [!notation]
> - $a$ — the output weight vector of the linear readout.

## Remarks

- The source remarks that this parameterization has the same predictions and training dynamics as the standard one up to a scaling factor of the learning rate for each parameter tensor.
- The source writes $H$ for the number of hidden layers and $d$ for the input dimension; this wiki writes $L=H+1$ for the total depth and keeps $d$ for the input dimension.
