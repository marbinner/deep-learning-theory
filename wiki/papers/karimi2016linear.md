---
type: paper
title: "Linear Convergence of Gradient and Proximal-Gradient Methods Under the Polyak-Łojasiewicz Condition"
authors: [Hamed Karimi, Julie Nutini, Mark Schmidt]
year: 2016
venue: "Machine Learning and Knowledge Discovery in Databases (ECML PKDD 2016), Lecture Notes in Computer Science"
doi: 10.1007/978-3-319-46128-1_50
arxiv: "1608.04636"
summary: Shows that the Polyak-Łojasiewicz inequality, which does not need convexity, is weaker than the conditions used to prove linear convergence without strong convexity, and analyses gradient and stochastic methods under it.
review: draft
---

## What it shows

- States the Polyak-Łojasiewicz (PL) inequality: half the squared gradient norm is at least a positive constant times the excess of the objective over its optimal value, at every point, and notes that it implies every stationary point is a global minimum while it does not imply a unique solution.
- Theorem 2.1: with a Lipschitz gradient and the PL inequality, gradient descent with a step size of one over the Lipschitz constant has a global linear rate, the excess loss falling by the factor one minus the ratio of the two constants at each step. The proof does not assume convexity.
- Theorem 2.2: for a function with a Lipschitz gradient, strong convexity implies essential strong convexity, which implies weak strong convexity, the restricted secant inequality, the error bound, the PL inequality, and quadratic growth, in that order; the error bound and PL are equivalent, and with convexity added PL, quadratic growth, the error bound and the restricted secant inequality are equivalent.
- Theorem 3.2: under the PL inequality and a bounded second moment of the stochastic gradient, stochastic gradient descent with a decreasing step size converges at a sublinear rate, and with a constant step size converges linearly up to a level proportional to the step size.
- Gives the same treatment to randomized and greedy coordinate descent, sign-based gradient methods, variance-reduced methods, and a proximal generalization of the inequality.

## Limits

- The rates are for the objective value, not for the distance to a solution, and the PL constant is not computed for a model; the paper says it is hard to characterize the functions that satisfy the inequality in general.
- The linear rate of Theorem 2.1 is for a step size of one over the Lipschitz constant, or the optimal step size at each step, and needs the gradient to be Lipschitz on the whole space.
- The paper reports no experiments; its contributions are the comparisons between conditions and the analyses of the methods.
- Deep networks with sub-optimal stationary points are not invex and so do not satisfy the inequality globally; the paper says this and describes a local phase in which the inequality is assumed to hold around a minimum.
