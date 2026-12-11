---
type: concept
title: "Polyak–Łojasiewicz condition"
summary: A condition on the training objective, weaker than strong convexity, under which gradient descent reaches a global minimum at a linear rate.
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Loss landscape]]"]
status: partial
review: draft
---

> [!claim]
> The squared gradient of the training objective is at least a constant times the excess loss, a condition weaker than strong convexity that still lets gradient descent reach a global minimum at a linear rate.

The **Polyak–Łojasiewicz condition** is an inequality between the gradient of a training objective and how far the value of the objective is from its best value. Its name joins the two papers of 1963 behind it, as [[karimi2016linear]] recount: Polyak introduced the inequality and used it to prove that gradient descent converges at a linear rate, and it is a special case of an inequality of Łojasiewicz from the same year. It matters for two reasons. It gives the linear rate without convexity or strong convexity, so it applies to objectives that are not convex at all. And it is one form in which the convergence of gradient descent on an over-parameterized network is now proved: [[liu2022loss]] show that a wide network satisfies it on a ball around its initialization, and that the local form is enough for a global minimum to lie in the ball.

## Intuition

The inequality compares two quantities that both vanish at a minimum. Close to a minimum at which the curvature is bounded below, the excess loss grows like the square of the distance to it and the gradient grows like the distance itself, so the two sides are of the same order and the inequality holds with a constant that measures that curvature. What it forbids is a point where the gradient is very small while the loss is still far from its best value: there the left-hand side is nearly zero and the right-hand side is not. Every stationary point is therefore a global minimum, as the definition note records, but the set of minima need not be a single point, and the inequality says nothing about its shape.

Strong convexity is the standard way to obtain it. Minimizing the inequality of strong convexity over its second point gives the bound of the condition here with the same constant, which is how [[karimi2016linear]] derive one from the other. The converse fails, and the gap is where the condition earns its place: an objective can be non-convex and still satisfy it, as the example below shows.

## The smallest model that shows it

One parameter is enough. Take

$$\mathcal{L}(\theta) = \theta^2 + 3\sin^2 \theta .$$

It is not convex — its second derivative is negative where $\cos 2\theta < -1/3$ — and [[karimi2016linear]] give it as an example of a function that satisfies the inequality, with constant $\mu = 1/32$. It is the smallest example of what the condition buys: by the theorem below, gradient descent on it reaches the global minimum at a linear rate, with the factor $1 - \mu/U$, where $U$ is the Lipschitz constant of its gradient, although the objective is not convex.

## Formal statement

The condition is the inequality itself, stated on a set of parameters that is usually the whole space.

![[Polyak-Lojasiewicz condition (definition)]]

The classical consequence is the linear rate, and its proof uses nothing beyond the inequality and a Lipschitz gradient.

![[Gradient descent converges linearly under the Polyak-Lojasiewicz condition]]

On the whole parameter space the inequality is too much to ask of a network: [[karimi2016linear]] note that a typical deep network has sub-optimal stationary points, and [[liu2022loss]] prove the condition only on a ball around the initialization of a wide network, with the width growing with the radius of the ball.

![[Wide neural networks satisfy the Polyak-Lojasiewicz condition in a ball around their initialization]]

The local form carries the conclusion of the global one within the ball: a ball of the radius set by the initial residual, in which the inequality holds, contains a global minimum, and gradient descent converges to one.

![[The Polyak-Lojasiewicz condition in a ball yields a global minimum and linear convergence]]

## Evidence and limits

The first theorem is proved for any objective with a Lipschitz gradient and a smallest value, convex or not, and its proof is two inequalities long. It bounds the objective value and not the distance to a solution, and its rate is the ratio of the constant of the inequality to the Lipschitz constant: a small constant of the inequality makes the factor close to one, and the bound falls slowly.

The second is a theorem about a network of finite width, not about a limit. The width must exceed a bound that grows as a power of the radius whose exponent grows with the depth, and as the inverse square of the gap between the smallest eigenvalue of the tangent kernel at the initialization and twice the constant of the inequality divided by the square of the bound on the last activation's derivative. The activations are assumed twice differentiable, which excludes ReLU, and the loss is the square loss. The statement is about the loss as a function of the parameters and involves no training; the convergence is a separate theorem that uses it.

Neither source reports an experiment on the condition. [[karimi2016linear]] say that they give no experimental results, and the statements of [[liu2022loss]] are theorems. The page therefore records what is proved, not what has been measured, and no figure of the wiki plots it.

What the condition does not say is worth keeping apart from what it says. It does not make the objective convex, it does not make the minimizer unique, and it says nothing about how fast the parameters approach a solution, only about how fast the value falls. A network whose landscape has sub-optimal stationary points does not satisfy it globally, which is why the results for networks are stated on a ball.

## Relation to other ideas

[[Strong convexity of the training objective]] is the classical sufficient condition, and the wiki records that it implies the condition here. The comparison of the inequality with the other conditions proposed for linear convergence without strong convexity — the error bound, the restricted secant inequality and quadratic growth among them — is the subject of [[karimi2016linear]].

For a network, the constant of the inequality is tied to the smallest eigenvalue of the tangent kernel. [[liu2022loss]] obtain it from the conditioning of the tangent kernel, and their Theorem 1 turns a lower bound on that eigenvalue into the inequality for the square loss, which is the bridge between this condition and the [[Neural tangent kernel]].

[[liu2022loss]] say that the analyses based on the constancy of the tangent kernel can be viewed within their framework of control of the Hessian norm. [[Global convergence in the kernel regime]] is the route through that constancy. The same inequality underlies the analysis of the cubic-regularized Newton method of Nesterov and Polyak, as [[karimi2016linear]] note.
