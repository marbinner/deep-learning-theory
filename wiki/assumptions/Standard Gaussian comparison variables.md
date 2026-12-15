---
type: assumption
summary: The matrix and the two vectors of the primary and auxiliary optimizations have independent standard normal entries.
axis: data
source: "[[thrampoulidis2014gaussian]]"
locator: "Definition II.1 and Theorem II.1"
review: draft
---

In the [[Primary and auxiliary optimization problems|primary and auxiliary optimizations]], the matrix $G \in \mathbb{R}^{n \times p}$ and the vectors $g \in \mathbb{R}^{n}$ and $h \in \mathbb{R}^{p}$ have independent entries, each drawn from the standard normal distribution $\mathcal{N}(0,1)$.

```quote
Let $\{\mathbf{G}^{(n)},\mathbf{g}^{(n)},\mathbf{h}^{(n)},{\mathcal{S}}_{\mathbf{x}}^{(n)},{\mathcal{S}}_{\mathbf{y}}^{(n)},\psi^{(n)}(\cdot,\cdot)\}_{n\in\mathbb{N}}$ be a GMT admissible sequence as in Definition II.1, for which the entries of $\mathbf{G},\mathbf{h}$ and $\mathbf{g}$ are drawn i.i.d. $\mathcal{N}(0,1)$.
```

## Remarks

- The source states the condition directly in the hypotheses of Theorem II.1, not as a separate named assumption.
- Independence between all entries is what makes the matrix and vector Gaussian terms comparable; the theorem has no other condition on the law of these variables.
- The theorem's statement (i) holds for this condition alone; the two-sided comparison (ii) and the solution norm limit (iii) also need [[Compact convex domains with a convex-concave coupling]].
