---
type: result
summary: "Averaging B independent draws from a distribution of vectors maps their coherence alpha to B alpha divided by 1 + (B-1) alpha."
rigor: proved
kind: theorem
provenance: published
source: "[[chatterjee2020making]]"
locator: "Theorem 3 (Stylized mini-batching)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Gradient coherence]]"]
quantity: ["[[Gradient coherence]]"]
about: ["[[Coherent gradients]]"]
review: draft
---

Let $\mathcal{G}$ be a probability distribution on vectors in $\mathbb{R}^p$ with $\mathbb{E}[v^\top v] > 0$, let $v_1, \dots, v_B$ be $B$ independent draws from $\mathcal{G}$ for an integer $B \ge 1$, and let $\mathcal{W}$ be the distribution of their average $\bar v = \frac{1}{B}\sum_{i=1}^{B} v_i$. Then

$$\alpha(\mathcal{W}) = \alpha(B\mathcal{W}) = \frac{B\,\alpha(\mathcal{G})}{1 + (B - 1)\,\alpha(\mathcal{G})},$$

where $B\mathcal{W}$ is the distribution of $B$ times a draw from $\mathcal{W}$, and $\alpha$ is [[Gradient coherence]]. The source writes the number of draws as `k`; here it is the batch size $B$.

```quote
#### Theorem 3 (Stylized mini-batching) .

Let $v_{1},v_{2},..,v_{k}$ be $k$ i.i.d. variables drawn from $\mathcal{V}$. Let $\mathcal{W}$ denote the distribution of the random variable $w=\frac{1}{k}\sum_{i=1}^{k}v_{i}$. We have,

$$\alpha(\mathcal{W})=\alpha(k\mathcal{W})=\frac{k\cdot\alpha(\mathcal{V})}{1+(k-1)\cdot\alpha(\mathcal{V})}$$

(8)
```

> [!notation]
> - $\bar v$ — the average of $B$ independent draws from $\mathcal{G}$.
> - $\mathcal{W}$ — the distribution of $\bar v$.

## Proof

In the source: the first equality is scale invariance of $\alpha$ (its Lemma 2), and the second expands the numerator and denominator of $\alpha(B\mathcal{W})$ and divides both by $B\mathbb{E}[v^\top v]$.

## Remarks

- The result is about a distribution on vectors and holds for every choice of the parts of a learning setup; it names no model or architecture.
- For $B=1$ the map is the identity, as the formula shows.
