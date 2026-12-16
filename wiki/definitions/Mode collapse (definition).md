---
type: definition
kind: property
summary: "A target distribution P and generator Q exhibit (epsilon, delta)-mode collapse when some set A of probability at least delta under P has probability at most epsilon under Q."
source: "[[lin2018pacgan]]"
locator: "Definition 1, Section 4.1"
review: draft
---

A target distribution $\mathcal{D}$ and a generator distribution $\mathcal{G}$ exhibit **$(\varepsilon,\delta)$-mode collapse** for some $0 \le \varepsilon < \delta \le 1$ if there exists a set $A \subseteq \mathcal{X}$ such that

$$\mathcal{D}(A) \ge \delta \qquad \text{and} \qquad \mathcal{G}(A) \le \varepsilon.$$

Larger $\delta$ and smaller $\varepsilon$ mean that a larger part of the target's mass is almost entirely absent from the generator, so a more severe mode collapse.

> [!notation]
> - $\mathcal{G}$ — the generator's distribution; the source writes it `Q`.
> - $A$ — the set of inputs whose target mass is large and generator mass small; the source writes it `S`.
> - $\varepsilon$ — an upper bound on the generator's mass on $A$.
> - $\delta$ — a lower bound on the target's mass on $A$.

```quote
A target distribution $P$ and a generator $Q$ exhibit $(\varepsilon,\delta)$-mode collapse for some $0\leq\varepsilon<\delta\leq 1$ if there exists a set $S\subseteq{\cal X}$ such that $P(S)\geq\delta$ and $Q(S)\leq\varepsilon$.
```

## Remarks

- The source writes the target as `P`, the generator as `Q`, and the set as `S`; this wiki keeps $S$ for the training sample and writes the set as $A$.
- The definition is about the marginal distributions of the target and generator, not about how the generator's latent code maps to outputs. The source separately calls the failure of distinct latent codes to map to distinct outputs mode collapse in a second sense, and restricts its definition to missing modes (Section 4).
- The property is asymmetric: $\mathcal{G}$ missing mass of $\mathcal{D}$ is mode collapse; $\mathcal{G}$ putting too much mass on a set is *mode augmentation*, defined symmetrically by swapping the two inequalities (Definition 2 of the source). Both contribute to the informal sense of mode collapse in the literature.
- If the generator has no mass on a set that carries target mass, the pair exhibits $(\varepsilon,\delta)$-mode collapse for $\varepsilon=0$ and any $\delta$ up to that set's target mass; a generator that misses a set of positive target mass therefore has some $(\varepsilon,\delta)$-mode collapse.
