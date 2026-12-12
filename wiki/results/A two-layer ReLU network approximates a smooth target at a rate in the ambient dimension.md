---
type: result
summary: A two-layer m-width ReLU network approximates a target with r continuous derivatives at uniform error m to the minus r over D below half the ambient dimension plus three halves, and m to the minus one half otherwise.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2025expressive]]"
locator: "Theorem 3.1"
assumes: ["[[Continuous target on a compact domain]]", "[[Target with bounded derivatives up to order s]]", "[[Two-layer ReLU network (definition)]]"]
independent-of: [data, initialization, objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Approximation error (definition)]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]"]
review: draft
---

Let $D, r \in \mathbb{N}$ and let $\mathcal{K} \subset \mathbb{R}^D$ be compact, with the target $f^\star$ of class $\mathcal{C}^r(\mathcal{K})$ continuous on it. For every width $m$, there is a [[Two-layer ReLU network (definition)|two-layer ReLU network]] of $m$ hidden units whose [[Approximation error (definition)|approximation error]] on $\mathcal{K}$ is at most

$$\lVert f^\star - \hat f \rVert_{L_\infty(\mathcal{K})} \le \begin{cases} O\bigl(m^{-r/D}\bigr), & r < \frac{D+3}{2}, \\ \tilde O\bigl(m^{-1/2}\bigr), & r \ge \frac{D+3}{2}. \end{cases}$$

The rate carries the ambient dimension $D$ in the exponent, so when the target has limited smoothness, $r \ll D$, the number of units needed for a given accuracy grows as a power of $D$: the [[Curse of dimensionality]] (Section 3.2, after the theorem).

```quote
#### Theorem 3.1 .

Let $D,K\in\mathbb{N}$, and $\Omega\subset\mathbb{R}^{D}$ be compact.
For any $f\in\mathcal{C}^{K}(\Omega)$ and $m\in\mathbb{N}$, there exits a two-layer ReLU neural network $f_{m}$ with $m$ hidden neurons such that

$\displaystyle\mathcal{E}_{2,m}^{\rm FFN}(f)\leqslant\|f-f_{m}\|_{L_{\infty}(\Omega)}\leqslant\begin{cases}\mathcal{O}\big(m^{-\frac{K}{D}}\big),\quad\text{ if }K<\frac{D+3}{2},\\
\tilde{\mathcal{O}}\big(m^{-\frac{1}{2}}\big),\quad\text{ otherwise}.\end{cases}$

When the smoothness of the target function is relatively low, i.e., $K\ll D$, the approximation rate $\mathcal{O}\big(m^{-\frac{K}{D}}\big)$ reveals that two-layer networks suffer from the curse of dimensionality (CoD).
```

> [!notation]
> - $D$ — the ambient dimension: the dimension of the space $\mathbb{R}^D$ in which the manifold is embedded.
> - $\mathcal{C}^r$ — the class of functions with $r$ continuous derivatives, as the [[Target with bounded derivatives up to order s]] assumption uses it.
> - $r$ — the order of the continuous derivatives of the target: the source writes it `K`, which this wiki renames because $K$ is a kernel.
> - $\mathcal{K}$ — the compact subset of the ambient space on which the target is approximated: the source writes it `\Omega`, which this wiki renames because $\Omega$ is an order of growth.
> - $\kappa$ — the smoothness exponent of a function, as in [[Smoothness exponent]]: the largest order of derivative that is continuous.

## Proof

The source states the result in its Section 3.2 as the classical approximation rate of two-layer ReLU networks for $\mathcal{C}^r$ functions and attributes it to Mao and Zhou (2023) and Yang and Zhou (2024); the source gives no proof, only the citation.

## Remarks

- The source quotes this rate as the dense baseline of its comparison: [[wang2025expressive]]'s Theorem 4.8 gives a shallow [[Mixture-of-experts layer (definition)|mixture-of-experts layer]] a rate governed by the intrinsic dimension $d \ll D$ of the manifold the inputs lie on instead of the ambient dimension $D$ (Table 1 of the source, "Improved efficiency over dense networks"). The comparison is per width: the experts of that theorem are 3-layer networks, and the activated-parameter comparison is argued in words, not stated as a theorem.
- The source writes the target as `f` and the derivative order as `K`; here the target is $f^\star$, the target function, and the order is $r$, because $f$ is the model's output and $K$ is a kernel in this wiki. The compact set is `\Omega` in the source and $\mathcal{K}$ here.
- The bound is for the best choice of weights of the network, and the statement says nothing about training.
- [[A smooth target needs epsilon to the minus d over s units of a shallow network]] states the same dimension dependence for smooth activations and a Sobolev target, with the number of units rather than the error; the two rates agree up to the constants of the source.
- The smoothness class here is the one of the [[Smoothness exponent]]: $\kappa(f^\star) \ge r$ means the target has $r$ continuous derivatives.