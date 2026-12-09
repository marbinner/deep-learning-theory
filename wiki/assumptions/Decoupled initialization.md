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

Let a [[connectivity mode|deep linear network with connectivity modes]] $a^\alpha$ and $\beta^\alpha$ for $\alpha = 1, \dots, m$ have hidden width $m$. The initialization is **decoupled** if there are pairwise orthogonal unit vectors $g^1, \dots, g^m$ in $\mathbb{R}^m$ such that, at $t = 0$, both $a^\alpha$ and $\beta^\alpha$ are parallel to $g^\alpha$ for $\alpha = 1, \dots, m$, and $a^\alpha = \beta^\alpha = 0$ for $\alpha > m$.

> [!notation]
> - $g^\alpha$ — the unit vector in $\mathbb{R}^m$ that gives the direction of connectivity mode $\alpha$ at a decoupled initialization.

## Remarks

- The two halves of a mode are allowed different lengths and either sign. The results that integrate the dynamics in closed form take them equal, $a^\alpha = \beta^\alpha$ at $t = 0$.
- Such an initialization is built from the singular value decomposition of the input-output correlation matrix: the weights of the first layer are the input singular vectors times a diagonal matrix times an orthogonal matrix, and the weights of the second layer are the output singular vectors times a diagonal matrix times an orthogonal matrix. The source gives this construction.
- The condition makes the modes orthogonal to each other at initialization, which removes the competition between them from the dynamics, so that the modes evolve independently. Random initial weights are not decoupled, and the source reports that trajectories from small random weights approximate the decoupled ones.
