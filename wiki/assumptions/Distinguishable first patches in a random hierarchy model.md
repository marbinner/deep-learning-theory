---
type: assumption
summary: In a random hierarchy model with fixed uniform rules, no possible first patch of a level is rare, and two first patches that are not synonyms give label distributions that differ by at least a power of the number of synonyms.
axis: [data, target]
source: "[[ren2026provable]]"
locator: "Assumption 4.1"
models: ["[[Random hierarchy model]]"]
review: draft
---

The data come from a [[Random hierarchy model (definition)|random hierarchy model]] of depth $D$ whose rules are given. All vocabularies and the set of labels have $v$ elements, every symbol has exactly $q$ representations and draws one of them uniformly, no representation belongs to two symbols, and the label is uniform. For a level $k = 1, \dots, D$ let a **first patch** of level $k$ be a value that the first $s$ features of that level can take together, and let $\psi_k(\mu)$ be the vector of the probabilities of the $v$ labels given that the first patch of level $k$ is $\mu$. There are constants $\kappa \ge 1$ and $\gamma > 0$ such that at every level $k$:

- every possible first patch has probability at least $1/(\kappa\, q v)$;
- for every two first patches $\mu$ and $\mu'$ that are not synonyms,

$$\lVert \psi_k(\mu) - \psi_k(\mu') \rVert \ge \gamma\, q^{-(D - k + 1)/2} .$$

> [!notation]
> - $\psi_k(\mu)$ — the vector of the probabilities of the labels, given that the first patch of level $k$ is $\mu$.
> - $\kappa$ — how far the probabilities of the possible patches may be from uniform.
> - $\gamma$ — the strength of the signal: the least distance of two label distributions, in units of $q^{-(D-k+1)/2}$.

```quote
Consider the $L$-level RHM $((\mathcal{V}_{l})_{l\in[L]_{0}},\mathcal{D}_{0},(\mathcal{Q}_{l})_{l\in[L-1]_{0}})$ with branching factor $s$ that is induced by a CFG, and is $(V,m)$-uniform and non-ambiguous. We assume the following are true. [...] (Nontrivial signal) For each level $l\in[L]$ and level- $l$ non-synonyms $\bm{\mu},\bm{\mu}^{\prime}\in\mathcal{P}_{l}$
```

## Remarks

- Synonyms give the same label distribution by definition. The second condition says that the label distribution tells all other pairs of patches apart, and by how much.
- The signal is weakest at the input, where the distance is of the order of $q^{-D/2}$. It is the order that the heuristic of [[Signal against sampling noise sets the sample complexity of the random hierarchy model]] finds.
- The condition concerns given rules and names no way to draw them. The source proves that rules drawn at random satisfy the second part with high probability, when $v$ and $q$ are of the order of $\log d$, the depth is at most of the order of $\log d / \log\log d$, and the draw keeps the first symbol of a representation uniform. The constant $\gamma$ is then no smaller than $d^{-o(1)}$ (Proposition B.1).
- The source also asks that $\gamma$ be no smaller than an inverse polynomial in $q$, $v$, $D$, $s$, $\kappa$ and $d^{o(1)}$, with $d$ the length of the input. Its bound on the number of samples shows the dependence on $\gamma$, so this note leaves $\gamma$ free.
- The source counts levels from the label, so its level `l` is level $D - l + 1$ here. It writes `m` for the number of synonyms, `V` for the vocabulary size, `K_ρ` for $\gamma$ and `q` for the label distribution.
- Rules with unequal probabilities are not covered. For those see [[Learning rare branches of a hierarchy]].
