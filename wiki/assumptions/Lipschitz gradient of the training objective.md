---
type: assumption
aliases: [L-smooth objective, Smooth objective]
summary: The gradient of the training objective does not change faster than a constant times the change in the parameters.
axis: objective
source: "[[ahn2022understanding]]"
locator: "Section 1"
review: draft
---

The training objective $\mathcal{L}$ has a gradient that is Lipschitz with constant $U > 0$ on the region the iterates visit:

$$\lVert \nabla_\theta \mathcal{L}(\theta) - \nabla_\theta \mathcal{L}(\theta') \rVert \le U \, \lVert \theta - \theta' \rVert \qquad \text{for all } \theta, \theta' ,$$

with $\lVert \cdot \rVert$ the Euclidean norm. For a twice continuously differentiable objective this is the same as the Hessian having all its eigenvalues in $[-U, U]$, so the largest of them, the [[Sharpness|sharpness]], is at most $U$.

```quote
A vast body of literature that analyzes (S)GD assumes that the cost $f$ is $L$-smooth (we say $f$ is $L$-smooth if $\|\nabla f({\bm{\theta}})-\nabla f({\bm{\theta}}^{{}^{\prime}})\|\leq L\|{\bm{\theta}}-{\bm{\theta}}^{{}^{\prime}}\|$ for all ${\bm{\theta}},{\bm{\theta}}^{{}^{\prime}}$), and subsequently exploits the associated “descent lemma”: [...]

$\displaystyle f({\bm{\theta}}^{t+1})\leq f({\bm{\theta}}^{t})-\eta\bigl(1-L\frac{\eta}{2}\bigr)\left\|{\nabla f({\bm{\theta}}^{t})}\right\|^{2}\,.$

(1.1)

To ensure descent via inequality (1.1), the condition [...]

$\displaystyle L<\frac{2}{\eta},$

(1.2)

is imposed. This condition ensure that GD decreases the cost $f$ at each iteration.
```

> [!notation]
> - $U$ — the upper bound on the curvature of the objective: the constant of the Lipschitz gradient, equal to the largest magnitude of an eigenvalue of its Hessian.

## Remarks

- The source writes `f` for the objective and `L` for the constant; the wiki writes $\mathcal{L}$ for the objective and $U$ for the constant. $L$ is the depth of a network in this wiki, so the two curvature bounds take letters of their own and a page that uses both says which it means.
- [[ahn2022understanding]] call the range of step sizes in which the objective decreases at every step the *stable* regime, and it is exactly this condition read against the step size: $U < 2/\eta$. The descent lemma (1.1) is what gives it: the step lowers the objective whenever $1 - U\eta/2 > 0$.
- The condition bounds the curvature from above only. [[rotaru2024exact]] bound it from below too, by a constant the source writes `μ`, and sort the objectives by the sign of that constant: convex at `μ` = 0, strongly convex above it and weakly convex below it. The condition here is that paper's with `μ` = -`U`, its class of smooth functions that are not necessarily convex.
- A network objective is a sum of terms, one per example, and its Hessian is not globally bounded; a result that uses this condition says whether it is assumed along the trajectory or everywhere.