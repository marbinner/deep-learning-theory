---
type: result
summary: The neural tangent kernel of a wide network of any standard architecture, with Gaussian factors and an independently sampled output layer, converges almost surely to a deterministic kernel.
rigor: proved
kind: corollary
provenance: published
source: "[[yang2020tensor]]"
locator: "Corollary 7.3"
assumes: ["[[Standard architecture]]", "[[Polynomially bounded nonlinearity]]", "[[Independently sampled zero-mean output layer]]", "[[Gaussian factors of the weights in the NTK limit]]", "[[Wide hidden layers]]"]
independent-of: [data, target, objective, algorithm]
review: draft
---

Let a network have a [[Standard architecture]], scalar output, and an [[Independently sampled zero-mean output layer]]. Let its nonlinearities and their weak derivatives be [[Polynomially bounded nonlinearity|polynomially bounded]], and let its weights and biases be initialized as in [[Gaussian factors of the weights in the NTK limit]]. Then, over any finite set of inputs, its neural tangent kernel converges almost surely to a deterministic kernel as its hidden widths tend to infinity as in [[Wide hidden layers]].

```quote
Let $f$ be a (possibly recurrent) neural network of standard architecture with scalar output and satisfying Condition 1. If its nonlinearities have polynomially bounded weak derivatives, then its NTK $\Theta$ converges almost surely, over any finite set of inputs, to a deterministic kernel $\mathring{\Theta}$ [...] as its widths go to infinity and each of its factored weights $\omega$ and biases $b$ are randomly initialized as $\omega_{\alpha\beta}\sim\mathcal{N}(0,\sigma_{\omega}^{2}),b_{\alpha}\sim\mathcal{N}(0,\sigma_{b}^{2})$ for some $\sigma_{\omega},\sigma_{b}\geq 0$.
```

## Proof

In the source, Section 7: write the forward and the backward pass of the network as one program in Netsor$^{\top}$, the extension of Netsor by matrix transposes, and apply the master theorem for such programs (Theorem 7.2). The output layer condition is what makes the program BP-like, so that the weight matrix in the backward pass may be treated as independent of the same matrix in the forward pass.

## Remarks

- The statement is about the tangent kernel at initialization. It does not say that the kernel stays constant during training, and the source leaves that to a later paper (Section 1, Section 8).
- The limit is computed as a sum over the matrix multiplications of the network of products of limiting inner products of forward and backward vectors (Eq. (12) of the source).
- The source also treats architectures with layer normalization or attention, which need the larger language Netsor$^{\top+}$ (Appendix B).
- The statement holds for every choice of inputs, which is why it lists the data among the parts it does not depend on; it names no target, objective or algorithm because it is a statement about the kernel at initialization.
