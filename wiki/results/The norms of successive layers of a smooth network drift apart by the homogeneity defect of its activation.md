---
type: result
summary: "Along gradient flow on any differentiable loss, the difference of the squared norms of successive layers changes at a rate given by how far the activation is from being homogeneous of degree one."
rigor: proved
kind: theorem
provenance: published
source: "[[rawal2026theory]]"
locator: "Theorem 3.1, Section 3"
assumes: ["[[Deep bias-free network with a continuously differentiable activation]]", "[[Gradient flow (definition)]]", "[[No explicit regularization]]"]
independent-of: [data, target, initialization, regime]
uses: ["[[Conserved quantity]]"]
about: ["[[Balancedness and conservation laws]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train a [[Deep bias-free network with a continuously differentiable activation|deep bias-free network with a continuously differentiable activation]] $\varphi$ by [[Gradient flow (definition)|gradient flow]] on an average $\mathcal{L}(\theta) = \mathbb{E}\, \ell(f(x;\theta), y)$ of any differentiable loss, without a penalty, where the average and the gradient can be exchanged. Let $h^{(l)}$ be the vector of inputs to the activations of layer $l$ on the example $x$, and let $\nabla_{h^{(l+1)}} \ell$ be the gradient of the loss of that example with respect to $h^{(l+1)}$. Then at every time and for every $l < L$

$$\frac{\mathrm{d}}{\mathrm{d}t} \Bigl( \lVert W^{(l+1)} \rVert^2 - \lVert W^{(l)} \rVert^2 \Bigr) = 2\, \mathbb{E} \Bigl[ \bigl( W^{(l+1)\top} \nabla_{h^{(l+1)}} \ell \bigr)^{\!\top} \psi\bigl(h^{(l)}\bigr) \Bigr] , \qquad \psi(u) = u\, \varphi'(u) - \varphi(u) ,$$

where the norms are square roots of the sums of squared entries and $\psi$ acts on each entry. The identity is exact and holds along the whole of training.

```quote
Assume that $\mathcal{L}$ is differentiable and, for every layer $j$, that the per-example gradient is integrable and satisfies [...] Define the homogeneity defect [...] Theorem 3.1 makes the conserved case transparent: if $\sigma((1+s)z)=(1+s)\sigma(z)$ (as is the case for $\sigma=\operatorname{Id}:x\mapsto x$), $\mathcal{R}_{\ell}=\mathcal{R}_{\ell+1}$ and the imbalance is constant, recovering the familiar conservation law for homogeneous networks
```

> [!notation]
> - $h^{(l)}$ — the vector of the inputs to the activations of layer $l$; for $l = L$ it is the output of the network.
> - $\psi$ — the homogeneity defect of the activation, which is zero exactly for activations that are homogeneous of degree one.
> - $u$ — a real number, the input of the activation.

## Proof

In the source, after the theorem. Scaling $W^{(l+1)}$ by a factor multiplies the output of the activation, and scaling $W^{(l)}$ multiplies its input. The rates of change of the two squared norms are the derivatives of the loss under the two scalings, and they differ by the defect.

## Remarks

- For an activation that is homogeneous of degree one the right side is zero, and the difference is a [[Conserved quantity]]. The theorem says how the law fails for tanh, GELU or Swish.
- If $\varphi(u)$ differs from $\varphi'(0) u$ by a power of $u$ near zero, the defect is of the order of that power. Small networks therefore stay close to balanced for long, which is what [[The time of the first escape of a deep smooth network is set by the number of layers that start small]] uses.
- The source also has a version for the matrices $W^{(l+1)\top} W^{(l+1)} - W^{(l)} W^{(l)\top}$ (Proposition 3.2).
