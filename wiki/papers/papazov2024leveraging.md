---
type: paper
title: "Leveraging Continuous Time to Understand Momentum When Training Diagonal Linear Networks"
authors: ["Hristo Papazov", "Scott Pesme", "Nicolas Flammarion"]
year: 2024
venue: ""
arxiv: "2403.05293"
summary: Characterizes momentum's implicit bias on diagonal linear networks through a continuous-time flow and shows small flow parameters yield sparser interpolants than gradient flow.
review: draft
---

## What it shows

- Momentum gradient descent with step size and momentum parameter has the continuous-time proxy given by the second-order flow with parameter the step size divided by the square of one minus the momentum, and a discretization of this flow with that effective step size recovers momentum gradient descent (Proposition 1).
- For least squares regression on linear predictors, momentum gradient flow converges to the projection of an effective initialization shifted from $w_0$ by the product of the flow parameter and the initial speed onto the interpolation set, where the flow parameter is written `\tau` in this wiki, so with zero initial speed momentum does not change the recovered solution (Proposition 2, attributed to Alvarez 2000).
- For a two-layer diagonal linear network trained on squared loss, the recovered interpolator of momentum gradient flow is the Bregman projection of a perturbed initialization under the hyperbolic entropy whose scale is the asymptotic balancedness, a path-dependent quantity that differs from the initial balancedness (Theorem 1). If the balancedness stays positive, then the asymptotic balancedness is coordinatewise smaller than the initial one, giving better sparsity guarantees than gradient flow (Corollary 2), and this holds for sufficiently small flow parameter, explicitly when it is at most $n$ times the smallest initial balancedness divided by the squared norm of the label vector (Proposition 3).
- For stochastic momentum gradient descent, the similarly characterized asymptotic balancedness is determined by sums over the trajectory (Theorem 2), and if the reparametrized iterates do not change sign then the asymptotic balancedness is smaller than the initial one (Corollary 3).
- Experiments on sparse uncentered regression show that the asymptotic balancedness, $\ell_1$ norm and test loss at convergence depend on the single effective parameter, the step size divided by the square of one minus the momentum, and that smaller balancedness tracks better sparsity and generalization (Figures 3 and 4).

## Limits

The continuous-time characterization assumes the momentum trajectory is bounded and that the asymptotic balancedness has no zero coordinate; boundedness of this non-convex second-order flow is not proved in general. The source states that the asymptotic balancedness depends on the entire trajectory and therefore that it cannot in general compare the momentum gradient flow interpolator with the gradient flow interpolator; the sparsity improvement is proved for the small-parameter regime where the balancedness stays positive, not for the empirically optimal parameter, which lies where the balancedness hits zero. The discrete characterization assumes convergence of the iterates and nonzero asymptotic balancedness, and the source could not prove that the iterates do not change sign for small flow parameter. The experiments are on one synthetic sparse regression setting, with uncentered data needed to clearly observe the effect, and averaged over five replications.
