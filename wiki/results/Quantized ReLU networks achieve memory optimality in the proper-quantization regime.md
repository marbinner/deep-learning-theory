---
type: result
summary: In the proper-quantization regime the family of quantized ReLU network classes achieves memory optimality in approximating the 1-Lipschitz unit ball on the interval.
rigor: proved
kind: corollary
provenance: published
source: "[[ou2024three]]"
locator: "Theorem 5.1, item 2, and Proposition 2.10"
assumes: ["[[Quantized ReLU network class]]", "[[Target in a Hölder ball on the unit cube]]", "[[Proper-quantization regime]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm]
shows: ["[[Memory optimality of a family of approximants]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
uses: ["[[Minimax approximation error]]"]
review: draft
---

Let $D_{2}$ and the bounds $E_{2,1},E_{2,2}$ be those of the [[Proper-quantization regime]]. The family of classes $\mathcal{R}_{\kappa}^{1}(m,L)$ with $m,L\ge D_{2}$ and $\kappa$ in the proper-quantization regime achieves [[Memory optimality of a family of approximants|memory optimality]] in the approximation of the [[Target in a Hölder ball on the unit cube|1-Lipschitz functions on $[0,1]$ bounded by one]] in the uniform norm.

```quote
The proper-quantization regime: For $b\in[E_{2,2}\frac{\log(W)}{L},E_{2,1}L\log(W))$, the minimax error satisfies $$c_{\ell}(W^{2}Lb)^{-1}\leq\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\leq C_{2}(W^{2}Lb)^{-1},$$ and is therefore contained in a polynomially decreasing band. Notably, by Proposition 2.10, in this regime $\{\mathcal{R}_{b}^{1}(W,L)):W,L\geq D_{2},b\in[E_{2,2}\frac{\log(W)}{L},E_{2,1}L\log(W))\}$ achieves memory optimality—in the sense of Definition 2.3—in the approximation of $H^{1}([0,1])$.
```

## Proof

The source combines the minimax error band of Theorem 5.1, item 2, with Proposition 2.10 of [[ou2024three]]: any infinite family with error at most a constant times $(m^{2}L\kappa)^{-1}$ has memory redundancy bounded above and minimax error tending to zero, hence achieves memory optimality in the sense of Definition 2.3.

## Remarks

- Memory optimality compares the number of bits used to store the network with the minimax code length of the target class; the source proves that the quantized networks stay within a constant factor of the information-theoretic minimum in this regime.
- This is a statement about approximation, not about training; the weights are chosen by the construction.
