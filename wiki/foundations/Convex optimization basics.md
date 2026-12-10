---
type: foundation
summary: "Smoothness, strong convexity and the convergence rates they give."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> Two bounds on the curvature of an objective — one from above and one from below — decide how fast [[Gradient descent (definition)|gradient descent]] approaches a stationary point with a constant step size, and for each step size below two over the upper bound the worst case that the two bounds allow is attained by a function in the class.

A training objective is a function of millions of parameters, and in general nothing is known about its curvature: it need not be bounded above or below. Two bounds are nonetheless the standard assumptions of convergence analysis, and every convergence statement about [[Gradient descent]] rests on one of them: that the curvature does not exceed a constant $U$, which is what it means for the gradient to be Lipschitz, and that it does not fall below a constant $C$, which sorts the objective into weakly convex, convex or strongly convex according to the sign of $C$. This page states those two conditions, states the exact rates that gradient descent has under them with a constant step size, and says what they do and do not tell a reader about training a network. The iteration itself, and the range of step sizes in which it lowers the objective, are on [[Gradient descent]].

## Definition

The two conditions are conditions on the objective as a function of the parameters, whatever data and whatever network the objective comes from, and both are stated in the wiki's notation: $U$ for the upper bound and $C$ for the lower one, since $L$ is the number of layers of a network here.

The first bounds the curvature from above: the gradient of the objective does not change faster than a constant times the change in the parameters.

![[Lipschitz gradient of the training objective]]

The second bounds the curvature from both sides at once, with $U$ as its upper bound and $C$ as its lower one, and it is the condition under which the exact rates below are stated.

![[Bounded curvature of the training objective]]

The lower bound of the second condition is the one that changes the answer. When it is positive the objective is strongly convex, and then it has a single minimizer; when it is zero the objective is convex; when it is negative, weakly convex.

![[Strong convexity of the training objective]]

The rates below are stated for [[Gradient descent (definition)|gradient descent]] with a step size that is the same at every step and below the stability threshold, which is the range in which one step lowers the objective.

![[Constant step size below the stability threshold]]

They measure progress by the [[Gradient norm of the iterates]] rather than by the distance to a minimizer, which would need the minimizer to be known, and the numerator of every bound is the gap between the objective at the first iterate and its smallest value.

![[Objective bounded below by its smallest value]]

## Facts used in this wiki

**The step size that lowers the objective, and the one that is best.** One step of the descent lemma lowers the objective whenever the step size is below two over the upper curvature bound, and this is the range in which every statement below holds [[ahn2022understanding]]. Above it the descent lemma says nothing, and on a quadratic the iteration diverges along the eigenvector of the Hessian whose eigenvalue is past the bound; that is the threshold that the [[Edge of stability]] is about, and [[Gradient descent]] states the statements on both sides of it.

**The exact rate under the two curvature bounds.** The bound that the two curvature bounds and the step size allow is not merely an upper bound: for every constant step size below two over the upper bound there is a function in the class that reaches it. This is the fact that the rest of the wiki uses when it says that a rate is *the* rate, and that the standard smooth bound is the weakest case of it.

![[Gradient descent with a constant step size has an exact worst-case bound on the gradient norm]]

**The best constant step size, and the linear rate it gives.** With a strongly convex objective the bound above is smallest at a step size that depends on the number of steps and rises to two over the sum of the two curvature bounds, where the rate becomes linear.

![[The optimal constant step size of gradient descent on a strongly convex objective is two over the sum of the curvature bounds]]

**What the two bounds are worth against each other.** The upper bound alone gives the standard rate of smooth non-convex optimization, and the source says that the proof of that rate "lacks the utilization of quadratic lower bounds and thus remains generally non-tight" [[rotaru2024exact]]. A lower bound on the curvature changes the step size that is best and the rate that is attained: it is the two bounds together that turn a sublinear bound into a linear one.

## Where it is used

- [[Gradient descent]] assumes the curvature bounds and the step size range that this page states, and its convergence and stability statements are the ones stated under them.
- [[Edge of stability]] is training at a step size past the stability threshold, where the sharpness of a trained network rises to $2/\eta$ and stays there: the threshold is the one this page's conditions bound the step size by, and the descent lemma that defines the stable regime is the one [[ahn2022understanding]] starts from.
- [[Learning dynamics of deep linear networks]] tracks gradient descent on an objective that is not convex, and its linear rate is proved under conditions that do not need the curvature bounds of this page; the least squares objective it studies has both bounds only when the design matrix has full column rank.
- [[Linear regression]] is the model in which the two curvature bounds can be written down exactly, as the smallest and the largest eigenvalue of $X^\top X$ up to the factor in front of the square, and in which the overparameterized regime is exactly the one in which the lower bound is zero.
- [[Implicit bias of gradient descent]] concerns what the iteration selects among the minimizers of an underdetermined problem. A strongly convex objective has a single minimizer, so there is nothing to select there; the selection is a question for the objectives whose lower curvature bound is zero or negative, which this page states the rates for as well.
