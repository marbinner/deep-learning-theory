---
type: result
summary: A depth-2L mixture-of-experts with E experts per layer approximates a compositional-sparsity target with E^L pieces at uniform error capped by the rate of the smoothest subfunction, far beyond the LE experts the network holds.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2025expressive]]"
locator: "Theorem 5.2"
assumes: ["[[Target on a product of manifolds with compositional sparsity]]", "[[Regular atlas of a compact manifold]]"]
uses: ["[[Smoothness exponent]]", "[[Mixture-of-experts layer (definition)]]"]
independent-of: [data, objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]", "[[Expressivity of mixture of experts]]"]
review: draft
---

Let the target $f^\star$ be of the [[Target on a product of manifolds with compositional sparsity|compositional-sparsity form]] on a product manifold $\mathcal{M} = \mathcal{M}_1 \times \cdots \times \mathcal{M}_L$: a composition of $L$ low-dimensional subfunctions $f^\star_{l,i}$, each defined on a chart $U_{l,i}$ of its factor, with $E$ charts per factor, so that $f^\star$ has $E^L$ pieces and only $LE$ subfunctions. Suppose the atlas of each factor is [[Regular atlas of a compact manifold|regular]]. Then for every width $m \ge \Omega(E^2)$ there is a depth-$2L$ [[Mixture-of-experts layer (definition)|mixture-of-experts layer stack]] $\Psi$ with $E$ experts per layer, each expert a 3-layer $m$-width dense ReLU network, whose [[Approximation error (definition)|approximation error]] on $\mathcal{M}$ is at most

$$\lVert f^\star - \Psi \rVert_{L_\infty(\mathcal{M})} \le \max_{l \in [L]}\ \max_{i \in [E]}\ \tilde O\Bigl(m^{-\frac{\kappa(f^\star_{l,i})}{d_l} \wedge \frac{1}{2}}\Bigr),$$

where $\kappa(f^\star_{l,i})$ is the [[Smoothness exponent|smoothness exponent]] of the subfunction on its chart and $d_l$ the intrinsic dimension of $\mathcal{M}_l$. The network holds $2LE$ experts in total, yet approximates a target with $E^L$ pieces: the number of pieces grows exponentially in the depth of the network, far past the $O(LE)$ regions a depth-$L$ network could model if each expert served one region (Section 5.1 of the source, "A naive limitation").

```quote
#### Theorem 5.2 (Main result) .

Let the target function $f$ be of the form (5), which comprises $E^{L}$ pieces.
For each $l\in[L]$, assume that the atlas $\{(U_{l,i},\phi_{l,i})\}_{i\in[E]}$ of $\mathcal{M}_{l}$ is regular (Definition 4.7).
Then there exists a depth-$2L$ MoE network $\Psi\in\mathcal{H}_{3,m}^{2L,E}$ with
$m\geqslant\Omega\big(E^{2}\big)$,
such that:

$\displaystyle\|f-\Psi\|_{L_{\infty}(\mathcal{M})}\leqslant\max_{l\in[L]}\max_{i\in[E]}\mathcal{E}_{3,m}^{\rm FFN}\big(f_{l,i}\big)$

$\displaystyle\leqslant$
$\displaystyle\max_{l\in[L]}\max_{i\in[E]}\underbrace{\mathcal{E}_{2,m}^{\rm FFN}\big(f_{l,i}\circ\phi_{l,i}^{-1}\big)}_{\text{approximate a {\color[rgb]{0.7,0,0} low-dimensional} function}}+\max_{l\in[L]}\max_{i\in[E_{l}]}\!\!\!\underbrace{\mathcal{E}_{2,m}^{\rm FFN}\big(\phi_{l,i}\big)}_{\text{approximate a {\color[rgb]{0.7,0,0} smooth} map}}\!\!\!\!\left\|f_{l,i}\circ\phi_{l,i}^{-1}\right\|_{\mathcal{C}^{1}([0,1]^{d_{l}})}$

$\displaystyle\leqslant$
$\displaystyle\max_{l\in[L]}\max_{i\in[E]}\tilde{\mathcal{O}}\Big(m^{-\frac{\kappa(f_{l,i})}{d_{l}}\wedge\frac{1}{2}}\Big).$
```

> [!notation]
> - $\mathcal{E}_{3,m}^{\mathrm{FFN}}(f)$ — the uniform approximation error of a target $f$ by 3-layer $m$-width dense ReLU networks.
> - $\kappa$ — the smoothness exponent of a function, as in [[Smoothness exponent]]: the largest order of derivative that is continuous.

## Proof

The source states the theorem in its Section 5.2 and defers the proof to its Appendix B. Each pair of MoE layers implements one factor: the $(2l-1)$-st and $2l$-th layers approximate the $E$ subfunctions $f^\star_{l,i}$ on their charts and assign each input to its expert, by the mechanism of [[A shallow mixture-of-experts approximates a function on a low-dimensional manifold at a rate in the intrinsic dimension|Theorem 4.8 of the source]]; stacking $L$ such blocks composes the representations hierarchically, which is what reaches the $E^L$ pieces with $2LE$ experts.

## Remarks

- The source's warm-up Theorem 5.3 states the same construction for the simpler class on $E^L$ unit cubes with one-dimensional subfunctions, with 2-layer experts of width $m \ge \Omega(E)$ and rate $\max_{l,i} O(m^{-\kappa(f^\star_{l,i}) \wedge 1/2})$: the simpler geometry of a cube removes the chart term and halves the depth of the experts.
- Each subfunction may be very smooth, $\kappa(f^\star_{l,i}) \gg 1$, while the composite $f^\star$ is only low-order smooth at the interfaces between pieces, $\kappa(f^\star) = 0, 1$: the theorem's gain over a direct approximation of $f^\star$ comes from decomposing the problem into localized subproblems, not from the smoothness of $f^\star$ itself (Section 5.2 of the source, after Theorem 5.3).
- The theorem is an existence result: it constructs the network and says nothing about whether training finds it. The bound holds on $\mathcal{M}$ itself, and no distribution on the inputs enters.
- The $E^L$ pieces are not arbitrary: the source's Example 5.1 reads them as the combinations of a math domain and a language domain, and the theorem needs the target to be of the compositional-sparsity class, not merely piecewise.
- The source's Experiment II fits the theorem: a depth-2 3-expert MoE approximates a piecewise function with $3^2 = 9$ pieces and an error that falls with the expert width, while a depth-1 6-expert MoE of comparable size plateaus (Table 4 of the source).
- The source writes the target as `f`, the subfunctions as `f_{l,i}` and the orders of growth with a calligraphic `O`; the statement here renames the target $f^\star$, the subfunctions $f^\star_{l,i}$ and the orders of growth $O$ and $\tilde O$, to the wiki's symbols.