---
type: assumption
summary: At initialization the two halves of every connectivity mode point along one common direction, and different modes use orthogonal directions.
axis: initialization
source: "[[saxe2013exact]]"
locator: "Section 1.3"
uses: ["[[Connectivity mode]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let a [[connectivity mode|deep linear network with connectivity modes]] $a^\alpha$ and $\beta^\alpha$ for $\alpha = 1, \dots, m$ have hidden width $m$. The initialization is **decoupled** if there are pairwise orthogonal unit vectors $g^1, \dots, g^m$ in $\mathbb{R}^m$ such that, at $t = 0$, both $a^\alpha$ and $\beta^\alpha$ are parallel to $g^\alpha$ for $\alpha = 1, \dots, m$, and $a^\alpha = \beta^\alpha = 0$ for every mode that is not among the $m$ active ones.

```quote
Therefore, to gain intuition for the general dynamics, we restrict our attention to a special class of initial conditions of the form $a^{\alpha}$ and $b^{\alpha}\propto r^{\alpha}$ for $\alpha=1,\ldots,N_{2}$, where $r^{\alpha}\cdot r^{\beta}=\delta_{\alpha\beta}$, with all other connectivity modes $a^{\alpha}$ and $b^{\alpha}$ set to zero [...] Here $r^{\alpha}$ is a fixed collection of $N_{2}$ vectors that form an orthonormal basis for synaptic connections from an input or output mode onto the set of hidden units. [...] It is straightforward to verify that starting from these initial conditions, $a^{\alpha}$ and $b^{\alpha}$ will remain parallel to $r^{\alpha}$ for all future time. Furthermore, because the different active modes are orthogonal to each other, they do not compete, or even interact with each other (all dot products in the second terms of (5)-(6) are $0$). Thus this class of conditions defines an invariant manifold in weight space where the modes evolve independently of each other.
```

> [!notation]
> - $g^\alpha$ — the unit vector in $\mathbb{R}^m$ that gives the direction of connectivity mode $\alpha$ at a decoupled initialization.

## Remarks

- The two halves of a mode are allowed different lengths and either sign. The results that integrate the dynamics in closed form take them equal, $a^\alpha = \beta^\alpha$ at $t = 0$.
- Such an initialization is built from the singular value decomposition of the input-output correlation matrix: the weights of the first layer are the input singular vectors times a diagonal matrix times an orthogonal matrix, and the weights of the second layer are the output singular vectors times a diagonal matrix times an orthogonal matrix. The source gives this construction.
- The condition makes the modes orthogonal to each other at initialization, which removes the competition between them from the dynamics, so that the modes evolve independently. The source reports that its solutions are an excellent approximation to trajectories from small random initial conditions, and that the scaled random Gaussian initialization does not find the decoupled submanifold (Section 3).
