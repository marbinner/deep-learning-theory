---
type: result
summary: Gradient descent on the least squares loss, started at zero with a small enough learning rate, converges to the least squares solution of minimum norm.
rigor: proved
kind: proposition
provenance: published
source: "[[hastie2022surprises]]"
locator: "Proposition 1"
uses: ["[[Minimum-norm least squares estimator]]"]
models: ["[[Linear regression]]"]
review: draft
---

Start gradient descent on the least squares loss from $\beta^{(0)} = 0$ and iterate

$$\beta^{(k)} = \beta^{(k-1)} + \eta \, X^\top \left( y - X \beta^{(k-1)} \right), \qquad k = 1, 2, 3, \dots,$$

with a learning rate $0 < \eta \le 1 / \lVert X \rVert^2$, where $\lVert X \rVert^2$ is the largest eigenvalue of $X^\top X$. Then $\beta^{(k)}$ converges to the [[minimum-norm least squares estimator]] as $k \to \infty$.

## Proof

The bound on the learning rate guarantees that the iterates converge to some least squares solution. Every iterate lies in the row space of $X$, so the limit does too, and the minimum-norm least squares solution is the only least squares solution in the row space.

## Remarks

The source states this as a well-known fact. It is the simplest instance of the implicit bias of gradient descent: the algorithm selects one interpolant among many without being told to.
