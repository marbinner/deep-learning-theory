---
type: result
summary: A causal inner product maps the unembedding direction of a concept to its embedding direction, so that the two representation spaces agree on one direction per concept.
rigor: proved
kind: theorem
provenance: published
source: "[[park2023linear]]"
locator: "Theorem 3.2"
assumes: ["[[Softmax language model]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Linear representation hypothesis]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a [[softmax language model]] have token and context representation spaces of dimension $D$, and let $\langle\cdot,\cdot\rangle_{\mathrm{C}}$ be a [[causal inner product]] on the space of differences of unembedding vectors. Suppose that for a [[concept variable]] $c$ there are $D-1$ concepts, each causally separable from $c$, whose [[unembedding concept direction]]s together with $\bar g_c$ form a basis of that space. Then the map $\bar g \mapsto \langle\bar g, \cdot\rangle_{\mathrm{C}}$ sends the unembedding direction of $c$ to its [[embedding concept direction]]:

$$\langle \bar g_c, \cdot \rangle_{\mathrm{C}} = \bar e_c^\top .$$

```quote
Theorem 3.2 (Unification of Representations) . Suppose that, for any concept $W$, there exist concepts $\{Z_{i}\}_{i=1}^{d-1}$ such that each $Z_{i}$ is causally separable with $W$ and $\{\bar{\gamma}_{W}\}\cup\{\bar{\gamma}_{Z_{i}}\}_{i=1}^{d-1}$ is a basis of $\mathbb{R}^{d}$. If $\langle\cdot,\cdot\rangle_{\mathrm{C}}$ is a causal inner product, then the Riesz isomorphism $\bar{\gamma}\mapsto\langle\bar{\gamma},\cdot\rangle_{\mathrm{C}}$, for $\bar{\gamma}\in\bar{\Gamma}$, maps the unembedding representation $\bar{\gamma}_{W}$ of each concept $W$ to its embedding representation $\bar{\lambda}_{W}$: $$\langle\bar{\gamma}_{W},\cdot\rangle_{\mathrm{C}}=\bar{\lambda}_{W}^{\top}.$$
```

## Proof

In the source, by the Riesz representation theorem: the map that sends a token-space vector to the linear function it induces through the inner product is an isomorphism from the token space to its dual, and the dual is the context space. The causal inner product makes this isomorphism send each unembedding direction to a vector orthogonal to the unembedding directions of all concepts causally separable from it, which is what the embedding direction is by the definition of the embedding direction and Lemma 2.4 (Appendix B.4).

## Remarks

The source writes the dimension as `d`; this note writes $D$, the dimension of the representation spaces of a [[softmax language model]].

This is the result the paper uses to make the two spaces comparable: it computes the embedding direction as the causal inner product's map of the unembedding direction, with the inner product of Equation 3.3, because finding pairs of prompts that satisfy the definition of the embedding direction directly is difficult in practice.