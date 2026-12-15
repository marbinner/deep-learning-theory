---
type: result
aliases: ["A purely convolutional network with zero padding is universal in depth"]
summary: A purely convolutional network of convolutions with linearly growing widths and ReLU approximates every continuous function on a compact set to arbitrary accuracy as its depth grows, with a parameter count linear in the depth.
rigor: proved
kind: theorem
provenance: published
source: "[[zhou2018universality]]"
locator: "Theorem A"
assumes: ["[[Continuous target on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $2 \le s \le d$ be the filter size. For any compact subset of $\mathbb{R}^d$ and any continuous target on it, in the sense of [[Continuous target on a compact set]], there exist sequences of filter masks and biases and a function of the hypothesis space of depth $J$ such that the uniform error between the target $f^\star$ and the network's function $f$ tends to zero as the depth $J \to \infty$:

$$\lim_{J\to\infty}\left\lVert f^\star - f \right\rVert_{C(\Omega)}=0.$$

The hypothesis space is the linear span of the final-layer features: the readout coefficients are fitted, while the convolutional layers are the weights. The network is purely convolutional — convolutions of fixed filter length $s$ with ReLU activations and widths growing linearly, $d_j = d + js$ — with no pooling and no fully connected layer; its total number of free parameters is $(5s+2)J + 2d - 2s - 1$, linear in the depth. Here $\Omega$ is the compact subset and $C(\Omega)$ the space of continuous functions on it with the uniform norm; the source writes both the domain and the hypothesis space with symbols this wiki reserves, so they are named in prose.

```quote
Theorem A.
Let $2\leq s\leq d$. For any compact subset $\Omega$ of ${\mathbb{R}}^{d}$ and any $f\in C(\Omega)$, there exist sequences ${\bf w}$ of filter masks, ${\bf b}$ of bias vectors and $f^{{\bf w},{\bf b}}_{J}\in{\mathcal{H}}^{{\bf w},{\bf b}}_{J}$ such that

$$\lim_{J\to\infty}\|f-f^{{\bf w},{\bf b}}_{J}\|_{C(\Omega)}=0.$$
```

> [!notation]
> - $J$ — the depth of the network: the number of convolutional iterations, with the readout linear in the final-layer features.
> - $s$ — the filter size of the convolutional masks, an integer with $2 \le s \le d$.
> - $\mathbf{w}$ — the sequence of the convolutional filter masks of the layers; the source writes it in bold.
> - $\mathbf{b}$ — the sequence of the bias vectors of the layers; the source writes it in bold.
> - $C(\Omega)$ — the space of continuous functions on a compact subset of the input space, with the uniform norm, the sup of the absolute value. The source writes the domain with the capital Greek letter omega; this wiki reserves it for the lower bound of an order, so the domain is named in prose.
> - $r$ — the integer index of the Sobolev space of the target of Theorem B in the remarks, with $r > 2 + d/2$; the source writes it `r`.
> - $F$ — the extension of the target to the whole space, a function of the Sobolev space, in the remarks; the source writes it `F`.
> - $c$ — an absolute constant of the source's bounds, in the remarks.

## Proof

In the source, Section 1 (Theorem A) and Methods. The proof factors a pre-assigned stacked direction vector into convolutions of short masks (Theorem C, via the factorization of the filter symbols as polynomials), so that the network computes a shallow-network-like feature map along the stacked direction; the universality of shallow ReLU networks then gives the approximation, and the depth $J$ is what the factorization needs.

## Remarks

- The result is an existence statement: it says a setting of the filters, biases and readout approximates the target, and says nothing about training finding one. The source names this limitation and the omission of pooling and fully connected layers on purpose (its Discussion, before its Methods and proofs).
- The theorem is a limit statement: no rate is given, and the depth at which a given accuracy is reached is not bounded here. A rate for smoother targets is Theorem B of the same paper: for $J \ge 2d/(s-1)$ and a target that is the restriction of a function of the Sobolev space of integer index $r > 2 + d/2$, the uniform error is at most $c \lVert F \rVert \sqrt{\log J}\, J^{-1/2 - 1/d}$, where $F$ is the extension of the target to the whole space and $c$ an absolute constant; see [[Target in the unit ball of a Sobolev space]] for the condition on the target.
- The hypothesis space is the linear span of the final-layer features, so the readout is fitted by least squares while the convolutions are the weights; the source keeps the convolutions and the readout apart on purpose.
- The parameter count $(5s+2)J + 2d - 2s - 1$ is linear in the depth and the width grows linearly in the depth, $d_j = d + js$; the source compares this with the quadratic count of a fully connected network of the same widths (Section 1).
- The theorem says nothing about the target being translation equivariant; every purely convolutional network is translation equivariant on the whole space, so the result is about the class of all continuous targets the architecture can represent in the limit, not about equivariant targets only.