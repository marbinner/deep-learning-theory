---
type: result
summary: In a feed-forward network with continuous homogeneous activations, the total synaptic saliency of the parameters into a hidden unit equals that of the parameters out of it, at every initialization and every step of training.
rigor: proved
kind: theorem
provenance: published
source: "[[tanaka2020pruning]]"
locator: "Section 4, Theorem 1"
assumes: ["[[Continuous homogeneous activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Pruning at initialization]]"]
review: draft
---

Let $f(x;\theta)$ be a feed-forward network whose activation satisfies [[Continuous homogeneous activation]], and let $\zeta$ be the [[Synaptic saliency]] of a scalar function $\mathcal{R}$ of its output. For a hidden unit $u$, let $\zeta^{\mathrm{in}}_u$ be the sum of the synaptic saliency of the parameters into $u$, the bias included, and $\zeta^{\mathrm{out}}_u$ the sum of the synaptic saliency of the parameters out of $u$. Then

$$\zeta^{\mathrm{in}}_u = \zeta^{\mathrm{out}}_u$$

for every hidden unit $u$, at every initialization and at every step of training.

> [!notation]
> - $u$ — a hidden unit of the network.
> - $z_j$ — the input to unit $j$: the weighted sum of the activations of the layer below.

```quote
For a feedforward neural network with continuous, homogeneous activation functions, $\phi(x)=\phi^{\prime}(x)x$, (e.g. ReLU, Leaky ReLU, linear), the sum of the synaptic saliency for the incoming parameters (including the bias) to a hidden neuron ($\mathcal{S}^{\text{in}}=\langle\frac{\partial\mathcal{R}}{\partial\theta^{\text{in}}},\theta^{\text{in}}\rangle$) is equal to the sum of the synaptic saliency for the outgoing parameters from the hidden neuron ($\mathcal{S}^{\text{out}}=\langle\frac{\partial\mathcal{R}}{\partial\theta^{\text{out}}},\theta^{\text{out}}\rangle$).
```

## Proof

In the source, Appendix 9. The proof writes the input of the unit as $z_j$ and its output as $\varphi(z_j)$, and uses homogeneity, $\varphi(z_j) = \varphi'(z_j) z_j$, to show that the sum of the saliency of the outgoing weights, $(\partial \mathcal{R}/\partial \varphi(z_j)) \, \varphi(z_j)$, equals the sum of the saliency of the incoming weights, $(\partial \mathcal{R}/\partial z_j) \, z_j$.

## Remarks

- The source writes the sums as `S^in` and `S^out`, with the inner product $\langle \partial\mathcal{R}/\partial\theta, \theta \rangle$ over the incoming and the outgoing parameters. This page writes them as $\zeta^{\mathrm{in}}_u$ and $\zeta^{\mathrm{out}}_u$.
- Summing the statement over the units of a layer gives a layer-wise version, and summing over a set of parameters that separates the inputs from the outputs gives the network-wise version: the total saliency of such a set equals $\langle \partial\mathcal{R}/\partial x, x \rangle$ (Theorem 2 of the source).
- The source reports that the law holds in its experiments for the dense, convolutional, pooling and residual layers of a VGG-19 at initialization, and that SNIP, GraSP and magnitude pruning all obey an approximate version of it (Section 4).
- The statement is about one scalar function $\mathcal{R}$; it does not say that the saliency of a parameter is large, only how the saliencies of the parameters around a unit balance.
