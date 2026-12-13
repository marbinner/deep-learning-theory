---
type: result
summary: "For a deep ReLU network with a fixed first layer, Gaussian inputs and infinite widths above the first, the average gradient outer product of the network equals the first layer's Gram matrix scaled by the inverse of its width."
rigor: proved
kind: theorem
provenance: published
source: "[[radhakrishnan2022mechanism]]"
locator: "Theorem 1"
assumes: ["[[Gradient descent with a fixed first layer]]", "[[Infinite widths of the layers above the first]]", "[[A gradient independence ansatz for the weights in the gradient]]", "[[Isotropic Gaussian covariates]]", "[[Bias-free fully connected ReLU network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Average gradient outer product]]"]
independent-of: ["target", "objective"]
supports: ["[[Neural feature ansatz]]"]
review: draft
---

Let the network be a depth-$L$ fully connected network with ReLU activation, the first layer's weight matrix $W^{(1)}$ fixed at any value, and the layers above it sampled i.i.d. and fixed. Let the inputs be standard Gaussian in $d$ dimensions. If the widths of the layers above the first are sent to infinity, with the weights of those layers sampled with zero mean and unit second moment entry-wise, and if the gradient independence ansatz holds, then the [[Average gradient outer product (definition)|average gradient outer product]] of the network with respect to the first layer's input, averaged over the inputs $x$ and over the output weights $a$ of the readout layer, in the limit as the widths of all layers above the first go to infinity, equals the first layer's Gram matrix scaled by the inverse of its width:

$$\frac{1}{m_1} {W^{(1)}}^\top W^{(1)} = \mathbb{E}_x\left[ \lim_{\text{widths} \to \infty} \mathbb{E}_a\left[ \nabla f(x)\, \nabla f(x)^\top \right] \right],$$

where $m_1$ is the width of the first layer and the expectation over $a$ is over the output weights of the readout layer. The source applies the theorem recursively in a layer-wise training scheme: prove the statement for the first layer with the layers above it at their i.i.d. initialization, then fix that layer and apply the theorem to the second layer, and proceed inductively; at each step the layers above the current one stay at their i.i.d. initialization.

```quote
Let $f$ denote an $L$-hidden layer network with ReLU activation ${\phi(z)=\max\{0,z\}}$. Suppose we sample weights $a_{k^{\prime}},W_{\ell}$ for $\ell>1$ in an i.i.d. manner so that $\mathbb{E}\left[a_{k^{\prime}}^{2}\right]=1$, $\mathbb{E}\left[W_{\ell,k^{\prime\prime}}^{2}\right]=1$, $\mathbb{E}[a_{k^{\prime}}]=0$, and $\mathbb{E}\left[W_{\ell,k^{\prime\prime}}\right]=0$. Suppose $W_{1}$ is fixed and arbitrary. Let $\{(x_{i},y_{i})\}_{i=1}^{n}\subset\mathbb{R}^{d}\times\mathbb{R}$. If $x\sim\mathcal{N}(0,I_{d})$, then

$\displaystyle\frac{1}{k_{1}}W_{1}^{\top}W_{1}
=\mathbb{E}_{x}\left[\lim_{k_{2},\ldots,k_{L}\to\infty}\mathbb{E}_{a}\left[\nabla_{x}f(x){\nabla_{x}f(x)}^{\top}\right]\right]~.$

Theorem 1 can be directly applied in a recursive fashion to prove the ansatz holds for any layer of a deep network.
```

## Remarks

- This is the most general of the source's provable cases of [[Neural feature ansatz]]: deep, non-linear, arbitrary first layer, applied layer by layer. It needs three conditions at once: a fixed first layer with the layer-wise training scheme of the source, the infinite widths of the layers above it held at their i.i.d. initialization, and the gradient independence ansatz (which the source notes has been proved rigorously for fully connected ReLU networks elsewhere, reference [3] of the source).
- The statement is exact, not approximate: in the limit the two matrices are equal, not merely proportional. The scaling by the inverse of the first layer's width comes from the normalisation of every layer's weights by the square root of a constant over that layer's width (the source writes its constant and widths as `c_\phi` and `k_\ell`): the gradient then carries the constant to the power of the depth over the product of the widths of all the layers, and in the limit each layer above the first cancels its factor of the inverse of its width against the squared terms of its sum by the law of large numbers, while the first layer's factor remains because its weights are fixed and not re-sampled.
- The theorem does not cover a finite network trained to convergence: for that the source reports empirical correlations (median above $0.85$ across layers on 121 tabular tasks), and [[beaglehole2024average]] reports about $0.74$ at the end of training for MLP and ResNet with small initialization.
- The proof is in the source's Appendix A and uses the Gaussian integration by parts identity of the source's reference [36], together with the gradient independence ansatz to decouple the weights in the gradient.