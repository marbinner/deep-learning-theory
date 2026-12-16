---
type: assumption
summary: "The inverse operator of the boundary value problem is locally Lipschitz continuous near the data, so a small change in the data moves the solution by at most a constant times that change."
axis: target
source: "[[liu2024preconditioning]]"
locator: "Theorem 3.3"
review: draft
---

The boundary value problem is well posed, so its inverse operator $\mathcal{G}^{-1}$, which maps the data to the solution, is well defined. It is Lipschitz continuous in a neighbourhood of the data $\nu$ of the problem: there is a constant $\mathsf{L} \ge 0$ such that

$$\lVert \mathcal{G}^{-1}[\nu_1] - \mathcal{G}^{-1}[\nu_2] \rVert \le \mathsf{L} \, \lVert \nu_1 - \nu_2 \rVert$$

for the data $\nu_1, \nu_2$ in that neighbourhood.

```quote
Aligning with the observation that most real-world physical phenomena exhibit smooth behavior with respect to their sources, we assume that $\mathcal{F}^{-1}$ is locally Lipschitz continuous and present the subsequent theorem. [...] If $\mathcal{F}^{-1}$ is $K$-Lipschitz continuous with $K\geq 0$ in some neighbourhood of $f$, we have:
```

> [!notation]
> - $\mathcal{G}^{-1}$ — the inverse of the differential operator of the equation, which maps the data of the boundary value problem to its solution; the source writes $\mathcal{F}$, and the wiki's global symbol $\mathcal{F}$ is reserved for a function class.
> - $\nu$ — the data of the boundary value problem, as one element of the space in which the problem is stated; the source writes $f$ for it, which the wiki's global symbol $f$ reserves for a model output. The same meaning as in [[The relative condition number of a boundary value problem solved by a physics-informed neural network]].
> - $\mathsf{L}$ — the Lipschitz constant of the inverse operator; the source writes $K$ for it.

## Remarks

- The assumption is the source's stated reason for the whole analysis: real-world physical phenomena exhibit smooth behavior with respect to their sources, and the Lipschitz inverse turns a small residual into a small error in the solution.
- It is a condition on the problem, not on the network or the training: it holds or fails for the boundary value problem itself.
- The source states the Lipschitz property as an assumption before Theorem 3.3 and uses it there to bound the error of the network by the residual.