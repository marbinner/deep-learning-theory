---
type: assumption
summary: The training objective is smooth, definable in an o-minimal structure, and its unregularised gradient flow is bounded.
source: "[[boursier2025theoretical]]"
locator: "Assumption 1"
review: draft
---

Let $\mathcal{L} : \mathbb{R}^p \to \mathbb{R}_{+}$ be the training objective, as a function of all trainable parameters $\theta$. The assumption has three parts:

- $\mathcal{L}$ is three times continuously differentiable, and its third derivative is locally Lipschitz.
- $\mathcal{L}$ is definable in an o-minimal structure.
- For the initialization $\theta_0$, the solution of the unregularised gradient flow $\mathrm{d}\theta_t / \mathrm{d}t = -\nabla \mathcal{L}(\theta_t)$ is bounded for all $t \ge 0$.

## Remarks

The first two conditions make the gradient flow well defined and ensure that a bounded trajectory converges to a limit point; they are satisfied by the usual objectives built from polynomials, logarithms and exponentials. Definability in an o-minimal structure is a technical tameness condition, not a statistical one.

The boundedness condition excludes classification settings in which the unregularised iterates diverge because the data can be separated perfectly. The source states it for the objective it calls `F` and the parameter vector it calls `w`; this note writes $\mathcal{L}$ and $\theta$.
