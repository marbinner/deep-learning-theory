---
type: result
summary: A depth-2 mixture-of-experts with E experts per layer approximates a target on a compact d-dimensional manifold at uniform error m to the minus kappa over d capped at one half, a rate in the intrinsic dimension instead of the ambient one.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2025expressive]]"
locator: "Theorem 4.8"
assumes: ["[[Data on a compact smooth manifold of intrinsic dimension d]]", "[[Regular atlas of a compact manifold]]"]
uses: ["[[Smoothness exponent]]", "[[Mixture-of-experts layer (definition)]]"]
independent-of: [objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]", "[[Expressivity of mixture of experts]]"]
review: draft
---

Let the inputs of a task lie on a compact smooth manifold $\mathcal{M}$ of intrinsic dimension $d$ in the ambient space $\mathbb{R}^D$, with $d < D$ ([[Data on a compact smooth manifold of intrinsic dimension d]]), and let the target $f^\star : \mathcal{M} \to \mathbb{R}$ be arbitrary. Suppose the charts of the atlas of $\mathcal{M}$ are [[Regular atlas of a compact manifold|regular]]: each coordinate map $\psi_i$ has smoothness exponent $\kappa(\psi_i) > (D+3)/2$. Then for every width $m \ge \Omega(E^2)$ there is a depth-2 [[Mixture-of-experts layer (definition)|mixture-of-experts layer]] $\Psi$ with $E$ experts per layer, each expert a 3-layer $m$-width dense ReLU network, whose [[Approximation error (definition)|approximation error]] on $\mathcal{M}$ is at most

$$\lVert f^\star - \Psi \rVert_{L_\infty(\mathcal{M})} \le \max_{i \in [E]}\ \tilde O\Bigl(m^{-\frac{\kappa(f^\star|_{U_i})}{d} \wedge \frac{1}{2}}\Bigr),$$

where $\kappa(f^\star|_{U_i})$ is the [[Smoothness exponent|smoothness exponent]] of the target on the chart $U_i$ and $\wedge$ is the minimum. The rate is governed by the intrinsic dimension $d$ and the local smoothness of the target, not by the ambient dimension $D$; against the dense baseline of [[A two-layer ReLU network approximates a smooth target at a rate in the ambient dimension]], which carries $D$ in the exponent, the source reads this as beating the [[Curse of dimensionality]] (Table 1 of the source).

```quote
#### Theorem 4.8 (Main result) .

Let $\mathcal{M}$ be a compact, $d$-dimensional smooth manifold in $\mathbb{R}^{D}$, with a regular atlas $\{(U_{i},\phi_{i})\}_{i\in[E]}$ (Definition 4.7).
Let the target function $f:\mathcal{M}\to\mathbb{R}$.
Then for any $m\geqslant\Omega\big(E^{2}\big)$,
there exists a depth-$2$ MoE network $\Psi\in\mathcal{H}_{3,m}^{2,E}$, with $E$ experts per layer, each being is a $3$-layer $m$-width dense networks,
such that:

$\displaystyle\|f-\Psi\|_{L_{\infty}(\mathcal{M})}\leqslant\max_{i\in[E]}\mathcal{E}_{3,m}^{\rm FFN}\big(f|_{U_{i}}\big)$

$\displaystyle\leqslant$
$\displaystyle\max_{i\in[E]}\underbrace{\mathcal{E}_{2,m}^{\rm FFN}\big(f|_{U_{i}}\circ\phi_{i}^{-1}\big)}_{\text{approximate a {\color[rgb]{0.7,0,0} low-dimensional} function}}+\max_{i\in[E]}\!\!\!\!\underbrace{\mathcal{E}_{2,m}^{\rm FFN}\big(\phi_{i}\big)}_{\text{approximate a {\color[rgb]{0.7,0,0} high-order smooth} map}}\!\!\!\!\!\!\left\|f|_{U_{i}}\circ\phi_{i}^{-1}\right\|_{\mathcal{C}^{1}([0,1]^{d})}$

$\displaystyle\leqslant$
$\displaystyle\max_{i\in[E]}\ \tilde{\mathcal{O}}\Big(m^{-\frac{\color[rgb]{0.7,0,0}\kappa(f|_{U_{i}})}{\color[rgb]{0.7,0,0}d}\wedge\frac{1}{2}}\Big).$
```

> [!notation]
> - $U_i$ — the $i$-th chart of the atlas of $\mathcal{M}$: the open set on which the coordinate map $\psi_i$ is defined.> - $\psi_i$ — the coordinate map of the $i$-th chart, sending the chart $U_i$ of the manifold into $[0,1]^d$: the source writes it `\phi`, which this wiki renames because $\varphi$ is the activation function.
> - $\mathcal{E}_{l,m}^{\mathrm{FFN}}(f)$ — the uniform approximation error of a target $f$ by $l$-layer $m$-width dense ReLU networks: the quantity of the [[A two-layer ReLU network approximates a smooth target at a rate in the ambient dimension|dense baseline]].
> - $\kappa$ — the smoothness exponent of a function, as in [[Smoothness exponent]]: the largest order of derivative that is continuous.

## Proof

The source states the theorem in its Section 4.2 and defers the proof to its Appendix A. The construction is two-stage: the first MoE layer, with a dense network that approximates the smooth partition functions of the atlas, and the gating of the second layer, route each input exactly to the expert of the chart $U_i$ that contains it; each expert then approximates the low-dimensional target $f^\star|_{U_i} \circ \psi_i^{-1}$ on the cube $[0,1]^d$ and the smooth chart map $\psi_i$, with the dense ReLU rate of [[A two-layer ReLU network approximates a smooth target at a rate in the ambient dimension]] supplying each of the two terms of the bound.

## Remarks

- The target $f^\star$ is arbitrary on $\mathcal{M}$, with no smoothness assumed of it beyond the chart regularity: the exponent $\kappa(f^\star|_{U_i})$ may be zero, and the bound caps at $m^{-1/2}$.
- The theorem says nothing about training: it is an existence result for the best choice of weights. It bounds the error on $\mathcal{M}$ itself and says nothing about the error off the support of the data, and no distribution on $\mathcal{M}$ enters.
- The source compares the rate with the dense baseline per width: the experts of this theorem are 3-layer networks, and the comparison of activated parameters — a dense network needs about $E$ times the parameters for the same accuracy, the source argues in its Section 4.2 — is stated in words, not as a theorem.
- The regularity condition on the atlas rules out no manifold: the source's Example 4.6 produces an atlas with linear charts, and its Corollary 4.9 shows that a linear chart removes the chart term from the bound and reduces each expert to a 2-layer network.
- The source's Experiment I fits the theorem: a 1-layer 4-expert MoE with width-10 ReLU experts keeps a test error near $3.4 \times 10^{-4}$ on a circle in $\mathbb{R}^D$ as $D$ grows from 16 to 128 (Table 3 of the source).
- The source writes the target as `f`, the chart map as `\phi_{i}` and the orders of growth with a calligraphic `O`; the statement here renames the target $f^\star$, the chart map $\psi$, and the orders of growth $O$ and $\tilde O$, to the wiki's symbols.