---
type: assumption
summary: The data distribution has two disjoint modes of equal probability, and one of them is overrepresented among the generator's samples.
axis: data
source: "[[eide2020sample]]"
locator: "Section 2.3"
review: draft
---

The data distribution has two disjoint modes of equal probability, and at the point under analysis the generator places more mass on one mode, written $\mathbb{O}$, than on the other, written $\mathbb{U}$.

> [!notation]
> - $\mathbb{O}$ — the overrepresented mode of the illustrative two-mode argument.
> - $\mathbb{U}$ — the underrepresented mode of the illustrative two-mode argument.

```quote
The fundamental problem with NS-GAN can be seen by considering real data with two disjunct, equiprobable modes. Suppose that one of these modes, $\mathbb{O}$, is overrepresented in generated data. For convergence, $G$ would need to shift probability mass from $\mathbb{O}$ to the underrepresented mode, $\mathbb{U}$.
```

## Remarks

- The assumption is the setup of the source's heuristic argument, not a condition of a proved theorem.
- It fixes equal data probabilities but allows the generator's masses to differ; it does not privilege one mode by its data probability.
