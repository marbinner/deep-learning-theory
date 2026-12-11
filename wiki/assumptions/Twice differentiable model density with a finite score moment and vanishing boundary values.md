---
type: assumption
summary: Every model density is twice continuously differentiable, the model score has a finite second moment under every distribution of the class, and the density and its gradient vanish at the boundary.
axis: architecture
source: "[[forbes2013linear]]"
locator: "Section 2.2, conditions (2) and (3)"
uses: ["[[Score function]]"]
review: draft
---

Every model density $q_\theta$ is twice continuously differentiable. The expected squared norm of its [[score function|score]] is finite under every distribution of the class, and $q_\theta$ and $\lVert\nabla q_\theta\rVert$ tend to zero as $x$ approaches the boundary of the input space.

```quote
Suppose the density $g$ of $Q\in\mathcal{P}$ is twice continuously differentiable and satisfies the regularity assumptions:

$$E_{X\sim P}{\left\|\nabla\log g(X)\right\|_{p}^{2}}<\infty\text{ for all \(P,Q\in\mathcal{P}\)}$$ (2)

as well as

$g(x)$ and $\left\|\nabla g(x)\right\|_{p}$ tend to zero as $x$ approaches the boundary of $\mathcal{X}$. (3)
```

> [!notation]
> - $g$ — a model density of the class.
> - $P$ — a distribution of the class, the one whose expectation the condition takes.
> - $Q$ — a distribution of the class, whose density is $g$.

## Remarks

- The source's conditions are on the model density $g$ of any $Q$ in the class and hold for every $P$ in the class; they do not mention the data score. This is why the Gaussian result assumes this note rather than the score matching regularity conditions of [[Smooth data density with a finite score moment]].
- The source writes the density `g`, the class `P`, its members `P` and `Q`, the input space `X` and the dimension `p`; this note writes $q_\theta$, the class, and the input space $\mathcal{X}$, and the wiki writes the dimension $d$.