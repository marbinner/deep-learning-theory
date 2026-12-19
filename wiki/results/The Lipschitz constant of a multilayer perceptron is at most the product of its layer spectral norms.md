---
type: result
summary: "For a multilayer perceptron whose activation functions are 1-Lipschitz, the Lipschitz constant is at most the product over the layers of the spectral norms of the weight matrices."
rigor: proved
kind: proposition
provenance: published
source: "[[scaman2018lipschitz]]"
locator: "Proposition 1"
assumes: ["[[One-Lipschitz activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[Lipschitz constant]]"]
architectures: ["[[Multilayer perceptron]]"]
about: "[[Approximation with stable intermediate layers]]"
review: draft
---

Let $f = T_L \circ \varphi_{L-1} \circ \cdots \circ \varphi_1 \circ T_1$ be a multilayer perceptron of $L$ layers, where each affine map is $T_l(x) = W^{(l)} x + b^{(l)}$ and each activation $\varphi_l$ is 1-Lipschitz in the sense of [[One-Lipschitz activation]]. Then the [[Lipschitz constant]] of $f$ in the Euclidean norm is at most

$$\mathrm{Lip}(f) \le \prod_{l=1}^{L} \lVert W^{(l)} \rVert,$$

where $\lVert W^{(l)} \rVert$ is the spectral norm of the weight matrix of layer $l$.

> [!notation]
> - $T_l$ — the affine map $x \mapsto W^{(l)} x + b^{(l)}$ of layer $l$.

```quote
For any MLP (see Definition 2) with $1$-Lipschitz activation functions (e.g. ReLU, Leaky ReLU, SoftPlus, Tanh, Sigmoid, ArcTan or Softsign), the AutoLip upper bound becomes $$\hat{L}_{AL}=\prod_{k=1}^{K}\|M_{k}\|_{2}.$$
```

## Proof

The source's Proposition 1 follows from the AutoLip bound of Section 4: the derivative of a composition is bounded by the product of the derivative norms of its factors, each 1-Lipschitz activation contributes a factor at most one, and each affine layer contributes the spectral norm of its weight matrix. Taking the supremum over inputs gives the product of the spectral norms.

## Remarks

- The source writes the depth as `K`, the weight matrices as `M_k`, and the upper bound as `\hat{L}_{AL}`; this note writes the depth $L$, the weight matrices $W^{(l)}$, and the Lipschitz constant $\mathrm{Lip}(f)$. The source's upper bound is produced by AutoLip, not necessarily the exact Lipschitz constant.
- The bound holds for arbitrary weights: it is a bound on the Lipschitz constant from above, not a characterization of it. The source notes that existing methods may significantly overestimate the constant (Abstract).
- For ReLU networks a tighter bound is the [[Split spectral norm product]], which takes the spectral norm of the submatrix of rows and columns that can be active at once.
- On [[Approximation with stable intermediate layers]]: this is the first stability ingredient of the question, proved for any multilayer perceptron of any depth and width with arbitrary weights and 1-Lipschitz activations ($T_l(x) = W^{(l)} x + b^{(l)}$): bounding the product of the spectral norms of the layer weight matrices bounds the network's Lipschitz constant, so a product bound of the kind the question asks to hold fixed as the approximation error shrinks is exactly a bound on the sensitivity of the network to input perturbations at every layer. It says nothing about how much width the bound needs to approximate a target: it bounds what an answer to the question can be on the stability side, in general feed-forward form rather than for a ReLU network on the unit cube.
