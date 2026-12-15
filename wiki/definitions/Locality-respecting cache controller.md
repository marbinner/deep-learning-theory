---
type: definition
kind: property
summary: "A cache controller whose choice of the next layer's cached tokens depends only on the representations at positions already accessed by the algorithm."
axis: architecture
source: "[[wang2026cache]]"
locator: "Definition 4.6"
architectures: ["[[Transformers]]"]
review: draft
---

A cache controller $C_l$ is **locality-respecting** if, for every input permutation $\gamma$ of [[Permutation pointer chasing]], the cache set $\mathcal{S}^{(l)}(\gamma)$ at layer $l$ depends only on the representations $\{u_j^{(l-1)}(\gamma):j\in T_l(\gamma)\}$ at positions the algorithm has already touched, where $T_l(\gamma)=\{0\}\cup\bigcup_{l'<l}\mathcal{S}^{(l')}(\gamma)$ is the cache support up to layer $l-1$. The representation $u_j^{(l)}(\gamma)$ of a position $j$ that does not participate in attention at layer $l$ is carried forward unchanged from the last layer at which it did. The source's Proposition 4.8 shows the recursive definition is well-defined: $T_l(\gamma)$, $\mathcal{S}^{(l)}(\gamma)$ and the representations at positions in $T_l(\gamma)$ are deterministic functions of $\gamma$ restricted to $T_l(\gamma)$.

```quote
A cache controller $C_{\ell}$ is locality-respecting if, for every $\pi$, the set $S^{(\ell)}(\pi)$ depends only on the representations $\{X^{(\ell-1)}_{j}(\pi):j\in T_{\ell}(\pi)\}$, where $T_{\ell}(\pi):=\{0\}\cup\bigcup_{\ell^{\prime}<\ell}S^{(\ell^{\prime})}(\pi)$ is the cache support up to layer $\ell-1$. (This recursive definition is well-defined, as shown in Proposition 4.8 below.)
```

> [!notation]
> - $C_l$ — the deterministic cache controller at layer $l$; the source writes it $C_{\ell}$.
> - $\mathcal{S}^{(l)}(\gamma)$ — the cache subset chosen at layer $l$ on input permutation $\gamma$; the source writes it $S^{(\ell)}(\pi)$.
> - $u_j^{(l)}(\gamma)$ — the layer-$l$ representation of token position $j$ on input $\gamma$; the source writes it $X^{(\ell)}_j(\pi)$.
> - $T_l(\gamma)$ — the cache support up to layer $l-1$: $\{0\}\cup\bigcup_{l'<l}\mathcal{S}^{(l')}(\gamma)$; the source writes it $T_{\ell}(\pi)$.

## Remarks

- The condition rules out a controller that reads representations of tokens it has never cached, which could leak information about out-of-cache tokens into later cache choices. The source says all practical KV-compression methods satisfy it, and its Remark 4.7 notes that the general model of Definition 2.1 allows the controller to depend on all representations.
- Under this restriction, two inputs that agree on the cache support $T(\gamma_1)$ produce the same cache trace and the same query state (the source's Lemma 4.10, trace equivalence), which is what lets the source construct adversarial permutations with a preserved trace.
- The source's Remark 4.7 and Open Problem 4 say removing the locality restriction is open; the source's lower bounds for the product conjecture are stated for this class.
