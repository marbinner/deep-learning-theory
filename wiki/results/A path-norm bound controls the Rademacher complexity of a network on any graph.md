---
type: result
summary: The Rademacher complexity of a network class on any graph of depth L whose path norm is at most a bound is at most a depth factor times that bound times the input norm over the square root of n.
rigor: proved
kind: corollary
provenance: published
source: "[[neyshabur2015norm]]"
locator: "Corollary 7"
assumes: []
independent-of: [data, target, initialization, regime]
quantity: ["[[Rademacher complexity (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Rademacher complexity]]"]
review: draft
---

Let $G$ be a directed acyclic graph of depth $L$ whose units are ReLU and which has one output node, and let the $\ell_1$ path norm of a network on $G$ be the sum over all paths from an input node to the output node of the product of the absolute values of the weights along the path. Fix a sample $x_1, \ldots, x_n \in \mathbb{R}^d$ and a bound $\Phi \ge 0$. Then the [[Rademacher complexity (definition)]] of the class of functions computed by networks on $G$ whose $\ell_1$ path norm is at most $\Phi$ satisfies

$$\operatorname{Rad}_n\left(\mathcal{C}^{G}_{\Phi_1 \le \Phi}\right) \le \sqrt{\frac{4^{L-1}\,\Phi^2 \cdot 4\log(2d)\,\sup_i \lVert x_i \rVert_\infty^2}{n}} .$$

The bound does not depend on the width of the network, which may be infinite, and it holds on any graph of depth $L$, not only on a layered one.

```quote
In particular, for any graph $G$ of depth $d$, we have that $\phi^{G}_{p}(f)\geq\gamma^{d}_{p,\infty}(f)$. Combining this observation with Corollary 2 allows us to immediately obtain a generalization bound for path regularization on any, even non-layered, graph: [...] For any graph $G$ of depth $d$ and any set $S=\{x_{1},\dots,x_{m}\}\subseteq\mathbb{R}^{D}$: [...] $\leq\sqrt{\frac{4^{d-1}\phi^{2}\cdot 4\log(2D)\sup\left\lVert{x_{i}}\right\rVert_{\infty}^{2}}{m}}$
```

> [!notation]
> - $G$ — the directed acyclic graph of the network, with its input nodes, hidden units and one output node.
> - $\Phi$ — the upper bound on the $\ell_1$ path norm of the network: the sum over the paths from the inputs to the output of the product of the absolute values of the weights along the path. The source writes `$\phi$` for it.
> - $\mathcal{C}^{G}_{\Phi_1 \le \Phi}$ — the class of functions computed by networks on the graph $G$ whose $\ell_1$ path norm is at most $\Phi$.

## Proof

In the source, the bound is Corollary 7, obtained by combining Theorem 6, which says that for any graph $G$ of depth $L$ the path norm is at least the smallest per-unit group norm of a depth-$L$ network computing the same function, with the width-independent Rademacher bound of Corollary 2, specialized to $p = 1$.

## Remarks

- The source writes `$m$` for the number of samples, `$d$` for the depth, `$D$` for the input dimension and `$H$` for the width; this note writes $n$, $L$, $d$ and $m$ for them, as the wiki does.
- The bound is stated for the hypothesis class of path-norm-constrained networks, not for a network trained by an algorithm; the source states no condition on the objective or the algorithm, so both are left out, a gap in the note and no claim.
- The source says that the inductive argument of its proofs cannot avoid an exponential dependence on the depth for ReLU networks, and gives a depth-independent bound only for anti-symmetric Lipschitz activations such as the ramp (Theorem 12).
- The bound is for a network on a graph of depth $L$; a layered [[Multilayer perceptron]] is one such graph, and the width is not bounded.
