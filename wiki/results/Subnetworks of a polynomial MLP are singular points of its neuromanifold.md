---
type: result
summary: "For a generic-enough polynomial activation, an A-subnetwork whose layer widths satisfy the stated rank condition computes a singular point of the neuromanifold."
rigor: proved
kind: theorem
provenance: published
source: "[[shahverdi2026learning]]"
locator: "Theorem 4.2"
assumes: ["[[Polynomial MLP (definition)]]", "[[A-subnetwork of a polynomial MLP]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Neuromanifold (definition)]]"]
review: draft
---

Let $f$ be a [[Polynomial MLP (definition)|polynomial MLP]] of depth $L$ with widths $m_0=d, \ldots, m_L=c$ and activation polynomial $\varphi(z)=\sum_{i=0}^r a_i z^i$ having at least $\dim(\mathcal{M})+1$ non-zero coefficients, where $\mathcal{M}$ is its [[Neuromanifold (definition)|neuromanifold]]. For each $i=1,\ldots,L-1$ let $A_i \subset \{1,\ldots,m_i\}$ be a proper subset, with $A_0=A_L=\emptyset$ as in the definition of an [[A-subnetwork of a polynomial MLP|A-subnetwork]], and suppose that for some $i \in \{0,\ldots,L-2\}$,

$$A_{i+1} \ne \emptyset \qquad\text{and}\qquad m_i - |A_i| \le m_j - |A_j| \quad \text{for every } j \le i.$$

If $\theta$ is an $\mathbf{A}$-subnetwork, then the function $f(\cdot;\theta)$ is a singular point of $\mathcal{M}$.

```quote
#### Theorem 4.2 .

Suppose that $\sigma$ has more than $\dim(\mathcal{M}_{\mathbf{d},\sigma})$ non-vanishing coefficients, i.e., $a_{t}\not=0$ for at least $\dim(\mathcal{M}_{\mathbf{d},\sigma})+1$ indices $t$11
1

In particular, it must hold that $r>\dim(\mathcal{M}_{\mathbf{d},\sigma})$..
For every $i=1,\ldots,L-1$, fix proper subsets $A_{i}\subset\{1,\ldots,d_{i}\}$. Suppose that for some $i=0,\ldots,L-2$, $A_{i+1}\not=\emptyset$ and $d_{i}-|A_{i}|\leq d_{j}-|A_{j}|$ for all $j\leq i$. If $\mathbf{W}\in\mathcal{W}$ is a $\mathbf{A}$-subnetwork, then $f_{\mathbf{W}}$ is a singular point of $\mathcal{M}_{\mathbf{d},\sigma}$.
```

> [!notation]
> - $A_i$ — the subset of units of hidden layer $i$ removed by the subnetwork, for $i=1,\ldots,L-1$.
> - $\mathbf{A}$ — the tuple $(A_1,\ldots,A_{L-1})$ of these subsets.
> - $c$ — the output dimension $m_L$.
> - $z$ — a scalar input to the activation polynomial.

## Proof

The source proves it in Section 4.2 by varying one hidden row and using the chain rule to exhibit derivatives of the parametrization that are linearly independent at a generic $\mathbf{A}$-subnetwork. The number of non-vanishing coefficients of $\varphi$ is assumed larger than $\dim(\mathcal{M})$ exactly so that these derivatives span a space of dimension larger than the dimension of the neuromanifold, which is what makes the tangent space at $f(\cdot;\theta)$ have excess dimension.

## Remarks

- The source's footnote in the quote explains the coefficient condition: it forces $r > \dim(\mathcal{M})$.
- The theorem gives sufficient conditions for singularities; whether all singular points of a polynomial MLP are represented by subnetworks is left open by the paper (Section 5). For deep linear MLPs and for polynomial CNNs the paper and earlier work settle this in the cases stated in its Introduction and Theorem 4.6.
- Subnetworks also appear in optimization: for $\varphi(0)=0$ the strict subnetworks are critically exposed for the quadratic loss, meaning they are critical points of the training loss for a non-negligible set of datasets (Theorem 4.3).
