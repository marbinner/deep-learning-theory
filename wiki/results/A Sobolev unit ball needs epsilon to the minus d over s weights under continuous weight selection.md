---
type: result
summary: If the weights of a ReLU architecture that approximates every target in a Sobolev unit ball are chosen continuously from the target, the architecture needs at least a constant times epsilon to the minus d over s weights.
rigor: proved
kind: theorem
provenance: published
source: "[[yarotsky2017error]]"
locator: "Theorem 3, and the paragraph after it"
assumes: ["[[Target in the unit ball of a Sobolev space]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]"]
review: draft
---

Fix the dimension $d$ and the order of smoothness $s$. Let a ReLU network architecture be capable of expressing every function in the [[Target in the unit ball of a Sobolev space|unit ball of the Sobolev space]] $\mathcal{W}^{s,\infty}([0,1]^d)$ with [[Approximation error (definition)|uniform error]] at most $\varepsilon$, and suppose the weights are selected by a map from the target to the weight space that is continuous. Then the architecture has at least $C\varepsilon^{-d/s}$ weights, with a constant $C$ that depends only on $s$.

```quote
Fix $d,n$. Let $W$ be a positive integer and $\eta:\mathbb{R}^{W}\to C([0,1]^{d})$ be any mapping between the space $\mathbb{R}^{W}$ and the space $C([0,1]^{d})$. Suppose that there is a continuous map $\mathcal{M}:F_{d,n}\to\mathbb{R}^{W}$ such that $\|f-\eta(\mathcal{M}(f))\|_{\infty}\leq\epsilon$ for all $f\in F_{d,n}.$ Then $W\geq c\epsilon^{-d/n},$ with some constant $c$ depending only on $n$.
```

> [!notation]
> - $\varepsilon$ — the accuracy to which the network approximates the target.
> - $C$ — the constant of the bound.

## Proof

The source states the bound in its Section 4.1 as the theorem of continuous nonlinear widths, quoting it from an earlier paper, and applies it to ReLU networks in the paragraph after it: the mapping $\eta$ is the architecture, $\mathbb{R}^W$ its weight space, and the continuous map sends each target to the weights that approximate it. The source gives no proof of the bound; the argument is that of the paper it quotes.

## Remarks

- The hypothesis of a continuous selection is what the bound needs, and the source stresses that it is crucial: the weights that minimize the error are known to depend discontinuously on the target, even for shallow networks. Without the hypothesis the source proves a weaker bound, of order $\varepsilon^{-d/(2s)}$, in its Section 4.2.
- The bound holds for any parameterized family, not only for ReLU networks; the paper applies it to ReLU architectures, which is how the statement here is phrased.
- The bound and the upper bound of [[Deep ReLU networks approximate a Sobolev target with weights of order epsilon to the minus d over s]] agree in the exponent: the upper bound carries an extra factor $\log(1/\varepsilon)$ in depth and size, so under continuous selection the two are tight up to that logarithm.
- The statement bounds the number of weights and says nothing about the depth.
