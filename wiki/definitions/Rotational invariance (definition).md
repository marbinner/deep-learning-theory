---
type: definition
kind: property
aliases: [Rotationally invariant kernel]
summary: A kernel depends on its inputs only through their inner product, so that it does not change under a rotation of the input space.
source: "[[ghorbani2021linearized]]"
locator: "Section 3"
models: ["[[Random features model]]", "[[Two-layer network]]"]
review: draft
---

A kernel $K$ on $\mathbb{R}^d$ is **rotationally invariant** if there is a function $\psi$ with

$$K(x, x') = \psi\left(\frac{x^\top x'}{d}\right)$$

for every $x$ and $x'$: the value of the kernel depends on the two inputs only through their inner product, and not on which directions those inputs point.

```quote
Notice that both kernels $H^{{\sf RF}}_{d}$, $H^{{\sf NT}}_{d}$ are rotationally invariant, namely
$H_{d}({\bm{S}}{\bm{x}}_{1},{\bm{S}}{\bm{x}}_{2})=H_{d}({\bm{x}}_{1},{\bm{x}}_{2})$ for $H_{d}\in\{H^{{\sf RF}}_{d},H^{{\sf NT}}_{d}\}$ and any $d\times d$ orthogonal matrix ${\bm{S}}$.
```

> [!notation]
> - $\psi$ — the function of the inner product that a rotationally invariant kernel is built from.

## Remarks

- A rotation of the input space leaves the inner product of two inputs unchanged, so such a kernel is unchanged by any rotation of the inputs; that is the equality the source writes above, in which `S` is the rotation and `H` the kernel. The condition is the symmetry that makes the [[Spherical harmonics]] of one degree an eigenspace of the kernel: a rotationally invariant kernel acts on the harmonics of degree $k$ by one number that depends on $k$ alone.
- The kernel of a fully connected network with independently Gaussian weights of layer-dependent variance is rotationally invariant: the source writes that for such a network, "as long as all the weights are initialized as independent centered Gaussians, with variance dependent only on the layer, the resulting NT kernel is rotationally invariant" (Section 3). It holds for the [[Random features model (definition)|random features model]] and for the [[neural tangent kernel]], and it is what lets one theorem cover both.
- The source writes `H` for the kernel and lets its radial function depend on the dimension; the form above calls that function $\psi$ and divides the inner product by $d$ because the source does, and the division only rescales the argument.
- A kernel that is not rotationally invariant, such as a convolutional kernel, is outside every statement here: [[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]] is about one.
