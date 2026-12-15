---
type: result
summary: "Averaging two or more independent vectors from a distribution never lowers their coherence, with equality only when the coherence is zero or one."
rigor: proved
kind: corollary
provenance: published
source: "[[chatterjee2020making]]"
locator: "Corollary 3.1 (Minibatch amplification)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Gradient coherence]]", "[[The coherence of an average of independent gradients is determined by their coherence]]"]
quantity: ["[[Gradient coherence]]"]
about: ["[[Coherent gradients]]"]
review: draft
---

Let $\mathcal{G}$ be a probability distribution on vectors in $\mathbb{R}^p$ with $\mathbb{E}[v^\top v] > 0$, and let $\mathcal{W}$ be the distribution of the average of $B > 1$ independent draws from $\mathcal{G}$. Then

$$\alpha(\mathcal{W}) \ge \alpha(\mathcal{G}),$$

with equality if and only if $\alpha(\mathcal{G}) = 0$ or $\alpha(\mathcal{G}) = 1$, where $\alpha$ is [[Gradient coherence]] and $\mathcal{W}$ is the distribution of [[The coherence of an average of independent gradients is determined by their coherence|the average of the draws]].

```quote
#### Corollary 3.1 (Minibatch amplification) .

$\alpha(\mathcal{W})\geq\alpha(\mathcal{V})$ with equality iff $\alpha(\mathcal{V})=0$ or $\alpha(\mathcal{V})=1$.

#### Proof.

From the previous theorem, the transformation in coherence due to stylized mini-batching is given by the map $\alpha\mapsto\frac{k\cdot\alpha}{1+(k-1)\cdot\alpha}$.
```

## Proof

In the source, from [[The coherence of an average of independent gradients is determined by their coherence]]: since $0 \le \alpha(\mathcal{G}) \le 1$ by [[Gradient coherence lies between zero and one]], one has $B \ge 1 + (B-1)\alpha(\mathcal{G})$, and multiplying by $\alpha(\mathcal{G})/(1+(B-1)\alpha(\mathcal{G}))$ gives the inequality; the fixed points of the map are $0$ and $1$.

## Remarks

- The source states the corollary without restricting $B$; the statement here takes $B > 1$, since for $B = 1$ the average is a single draw and equality holds for every $\alpha(\mathcal{G})$.
- The result is about a distribution on vectors and holds for every choice of the parts of a learning setup; it names no model or architecture.
