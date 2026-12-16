---
type: concept
summary: "In high dimension most critical points are saddles, and gradient methods escape them."
home: "[[Optimization]]"
prerequisites: ["[[Loss landscape]]"]
frameworks: []
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> In a high-dimensional non-convex objective, critical points of high error are almost all saddles rather than local minima, and gradient descent started from almost any initialization does not converge to a strict saddle; what is not guaranteed is how long the escape takes, and on one constructed function it takes exponentially many steps.

**Critical points and saddle points** are the points at which the gradient of the training objective vanishes, and the question of what an optimizer does when it reaches one. A [[Critical point|critical point]] is a local minimum, a local maximum, or a [[Strict saddle|saddle]] (points both above and below it in every neighbourhood; non-degenerately, a Hessian with both positive and negative eigenvalues), and a strict saddle is any critical point whose Hessian has a negative eigenvalue. The subject has two halves that were answered at different times and by different kinds of argument. The first half is a count: for an error function drawn at random, [[Critical points of a random function concentrate on a curve of index against error]] says that the critical points sit on a curve of the error against the fraction of negative curvatures, so that a critical point far above the global minimum is a saddle with high probability, and that critical points with high error are exponentially rare as local minima. The second half is a guarantee about an iteration: [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]] says that the initializations from which gradient descent converges to a strict saddle form a set of measure zero, without assuming that the critical points are isolated. The two halves do not add up to a bound on training time, and the gap between them is the third result on this page: [[Gradient descent takes exponential time to escape a chain of strict saddles]] is a smooth function on which the measure-zero statement holds and on which plain gradient descent still needs exponentially many steps, while [[Negative-curvature descent method|perturbed gradient descent]] on the same function needs polynomially many. This page states the three, with what each assumes and what each leaves out.

```figure
id: strict-saddle-descent
title: Gradient descent approaches a strict saddle along positive curvature and leaves along negative curvature
about: A schematic of the strict saddle of [[Critical points and saddle points]] and [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]]: the central dot is the strict saddle, the two arrows along the horizontal dashed line (positive curvature) point toward it, the two vertical arrows (negative curvature) point away, and the dashed line is the stable set of initializations that converge to it, which has measure zero.
frame: -4 .. 4 | -2.6 .. 2.6
line: (-3.5, 0) (3.5, 0) | | grey dashed
arrow: (-3.1, 0) (-0.45, 0) | positive curvature | above
arrow: (3.1, 0) (0.45, 0) | | above
arrow: (0, 0.45) (0, 2.35) | negative curvature | right
arrow: (0, -0.45) (0, -2.35) | | right
dot: (0, 0) | strict saddle | below
text: (-2.3, -0.75) | stable set, measure zero
```

## Intuition

The count is the reason to care about saddles at all. The paper notes that for one parameter the chance of hitting an exact saddle point, one with an eigenvalue of exactly zero, is zero, since it means picking an eigenvalue of exactly $0$; as the dimension grows it becomes exponentially unlikely to pick all the eigenvalues of one sign, so most critical points are saddle points, and the chance that all the directions around a critical point lead upward is exponentially small unless the point is at or near the global minimum ([[dauphin2014identifying]], Section 2). The random-matrix version of the same argument is the semicircle law: for a large Gaussian random matrix the eigenvalue distribution has its mode and its mean at zero, so the probability that a given eigenvalue is positive or negative is one half, and the eigenvalues of the Hessian at a critical point are distributed the same way except that the semicircle is shifted by an amount set by the error. For the global minimum the shift is so far right that all the eigenvalues are positive; as the error grows the spectrum shifts left and accrues more negative eigenvalues together with a density of eigenvalues around zero, which the source reads as a plateau around the saddle points at large error that slows a first-order method and gives the illusion of a local minimum.

What gradient descent does at a saddle follows from the same picture. Near a non-degenerate saddle point the objective is its quadratic approximation, and the paper says that a step of gradient descent points in the right direction along every eigen-direction — toward the critical point where the eigenvalue is positive, away from it where the eigenvalue is negative — and that its drawback is not the direction but the size of the step, which is small where the eigenvalue is small in absolute value ([[dauphin2014identifying]], Section 4). The Newton step rescales the gradient in each direction by the inverse of the eigenvalue, and along a negative eigenvalue it therefore moves in the direction opposite to the gradient step, up the hill and towards the critical point; together with the moves it makes towards the critical point along the positive directions this makes the saddle an attractor for the Newton method, which is why the paper uses it to find critical points of any index.

The guarantee of the second half reads off the same picture. At a strict saddle the Jacobian of one step of gradient descent, $I - \eta H$, has an eigenvalue greater than one in magnitude in the direction of negative curvature, so the points that converge to the saddle form a manifold of dimension equal to the number of non-negative eigenvalues of the Hessian, hence of measure zero; this is the argument of [[lee2016gradient]] that [[panageas2016gradient]] restates and generalises, and its contribution is that it does not need the critical points to be isolated: a network with a symmetry has a continuum of them, and the statement still holds.

## The smallest model that shows it

The example of [[panageas2016gradient]], Section 4.1, that shows a line of saddles is three-dimensional and has no local minimum at all. Take

$$\mathcal{L}(\theta_1, \theta_2, \theta_3) = 2\theta_1\theta_2 + 2\theta_1\theta_3 - 2\theta_1 - \theta_2 - \theta_3 ,$$

the function of [[panageas2016gradient]], Section 4.1. Its gradient is $(2\theta_2 + 2\theta_3 - 2,\; 2\theta_1 - 1,\; 2\theta_1 - 1)$, so the critical points are exactly the line

$$\theta^\star(w) = \left(\tfrac{1}{2},\, w,\, 1 - w\right), \qquad w \in \mathbb{R},$$

an uncountable set of [[Critical point|critical points]], none isolated. Their common Hessian has eigenvalues $-2\sqrt{2}$, $0$ and $2\sqrt{2}$, so every point of the line is a [[Strict saddle|strict saddle]], and the objective has no local minimum anywhere: its value along the line is $-1$, and it falls without bound off it. Gradient descent from almost every starting point leaves the neighbourhood of the line: the source says that effectively no trajectories converge to it and that the value of practically all trajectories goes to $-\infty$. The example is what separates the two things the theory has to keep apart: the critical points are not isolated, and the iteration still avoids them.

The next model up shows what the guarantee does not say. Take

$$\mathcal{L}(\theta_1, \theta_2) = \tfrac{1}{2}\theta_1^2 + \tfrac{1}{4}\theta_2^4 - \tfrac{1}{2}\theta_2^2 ,$$

the function of [[panageas2016gradient]], Section 4.2, the same function the paper it cites there as [12] uses, which is [[lee2016gradient]] and which gives it in its Section 3. Its critical points are $(0,0)$, $(0,1)$ and $(0,-1)$: the origin is a strict saddle and the other two are local minima, so this one has both kinds. Its gradient is not globally Lipschitz, so the theorem on the whole space does not apply, and the theorem on a forward invariant set does: on the box $(-1,1) \times (-2,2)$ the Hessian is bounded by $11$ in operator norm, one step with step size $1/12$ maps the box into itself, and the initial conditions from which gradient descent converges to the origin lie on the axis $\theta_2 = 0$, a set of measure zero. Uniform initialization in the box therefore reaches a local minimum with probability one. The globally Lipschitz version of the theorem does not cover this function, which is why the source states the second version and uses this example for it.

Neither model shows the third result, and that is the point of it: a chain of $p$ saddles, each escape taking at least a fixed factor more steps than the last, is what [[du2017gradient]] construct, and the factor compounds with the number of saddles.

## Formal statement

The three results below are the whole of what this page states. The first is a count for random functions and is not a theorem; the second and the third are theorems about an iteration.

![[Critical points of a random function concentrate on a curve of index against error]]

The count is a review of results obtained for random Gaussian error functions by replica theory and read off the same picture by random matrix theory, reported here as [[dauphin2014identifying]] reports them; nothing on this page states what those original papers show, since none of them is opened for this wiki. What it says about a network's loss is a measurement on two small ones, and the page says so where it says it.

![[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]]

This is the statement that makes the saddle a non-problem for gradient descent *in principle*: the initializations that fail are few, and no assumption about the shape of the critical set is needed. What it does not say is how many steps the escape takes, and the next result is a function on which it holds and the answer is exponential.

![[Gradient descent takes exponential time to escape a chain of strict saddles]]

The positive half of the same theorem is a quotation of the perturbed gradient descent guarantee of another paper, which this wiki has not opened; [[du2017gradient]] states it and this page reports it as that paper states it. [[du2017gradient]] compares its exponential lower bound with the asymptotic guarantee of [[lee2016gradient]] that gradient descent almost always escapes saddle points, and notes that its smoothness constants are polynomial in the dimension, so that its lower bound does not contradict the polynomial-time guarantee of perturbed gradient descent (Theorem 2.7 of the source).

The three statements rest on conditions that are worth naming, since they are what a reader would have to give up to move the results. The count assumes a random function and says nothing about a particular network. The measure-zero theorem assumes [[The Hessian at the critical points is bounded in operator norm|a Hessian bounded everywhere]] and [[Small constant learning rate|a constant step size below its reciprocal]]; convergence of the iterates is assumed only in the corollary that the limit is a local minimum (Corollary 12), and the source argues there that it holds for analytic objectives by the Łojasiewicz inequality (Remark 13). The exponential lower bound assumes [[Uniform initialization on a cube|an initialization with most of its mass in a box]] and smoothness constants polynomial in the dimension.

## Evidence and limits

**Proved.** Two theorems, both about deterministic gradient descent on a smooth objective, and neither about a network. [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]] is [[panageas2016gradient]]'s Theorem 2, with its Theorem 3 for a forward invariant domain and its Theorem 4 for a necessary condition on the step size. [[Gradient descent takes exponential time to escape a chain of strict saddles]] is [[du2017gradient]]'s Theorem 4.1, with Corollaries 4.2 and 4.3 extending it to approximate second-order stationary points and to every initialization with most of its mass in a box, the centred Gaussian included.

**Heuristic.** The count of critical points. [[dauphin2014identifying]] reviews Bray and Dean (2007) and Fyodorov and Williams (2007) for random Gaussian error functions and reads the semicircle law off the same picture; the three works are not opened for this wiki and this page states no more than the review says.

**Observed.** The measurement in [[dauphin2014identifying]], Section 3: on a small [[Multilayer perceptron|single-hidden-layer MLP]] trained on a downsampled MNIST, and on three-layer tanh networks trained with SGD on CIFAR-10, the critical points found by Newton's method concentrate on a monotonically increasing curve in the plane of the error against the index fraction, and the Hessian eigenvalue distribution has a large mode at zero, which the authors read as a plateau around every critical point. Two small sets of networks, and the critical points are wherever Newton's method converges from the starting points tried. The simulations of [[du2017gradient]], Section 5, are of its own construction at $5$ and $10$ parameters, where the number of steps to leave the $i$-th saddle grows by a fixed factor and the number the perturbed run needs stays about the same.

**Where the results do not reach.** The measure-zero theorem says nothing about the rate, about the [[Index of a critical point|index]] of the saddle avoided, about which local minimum is reached, or about degenerate critical points with no negative eigenvalue; it does cover strict saddles whose Hessian is singular; and it assumes the Hessian bounded everywhere on $\mathbb{R}^p$, a condition none of its sources states for the loss of a network. The exponential lower bound is for one constructed function whose local minima lie outside the initialization region, and [[du2017gradient]] leaves open whether gradient descent is slow when a local optimum lies inside it (Section 6). Whether the perturbation is necessary at all is the same paper's open question. Nothing on this page is a statement about the loss of a network trained on data: the landscape results for particular models are elsewhere, as [[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]] and [[A three-layer deep linear network learns the best rank-m approximation of its input-output correlation matrix]] are.

## Relation to other ideas

[[Loss landscape]] is the parent of this page: it is about the global shape of the objective, how its minima are joined, while this page is about the points where the gradient vanishes and what an iteration does at them. [[Spurious local minima]] is the other half of the same question, and the two are linked by the results on particular models: [[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]], from [[zhu2021geometric]], states in its Theorem 3.2 that, when the feature dimension is larger than the number of classes and the training samples in each class are balanced, in the regularized unconstrained features model (4) every critical point that is not a local minimizer is a strict saddle, and the remark that follows draws the consequence itself, that many first-order and second-order methods then converge to a global solution, since the results the remark cites at its references [50] and [53] ensure that (stochastic) gradient descent with a random initialization almost surely escapes the strict saddles; [53] is [[lee2016gradient]] and [50] is Ge, Huang, Jin and Yuan, *Escaping from saddle points — online stochastic gradient for tensor decomposition*, COLT 2015, which this wiki has not opened.

[[Hessian spectrum]] measures the same curvature from the other side: the bulk of eigenvalues near zero that the count above predicts as a plateau is what the measurement in [[dauphin2014identifying]], Section 3, finds at the critical points of its two networks, and [[Sharpness]] is the single number, the largest eigenvalue, that the step size has to respect. [[Edge of stability]] is where the sharpness sits during training, and [[Symmetries of the loss landscape]] is where a continuum of equivalent parameter vectors comes from in a network; the measure-zero theorem covers cost functions with uncountably many critical points, as the line of strict saddles of [[panageas2016gradient]], Section 4.1, is.

The method [[dauphin2014identifying]] proposes for the saddles it counts, the saddle-free Newton step, is a second-order method, and [[Second-order and natural gradient methods]] is where curvature-aware updates are collected; the reason plain gradient descent is slow at a saddle and the Newton step is attracted to it are both in Section 4 of that paper. [[Negative-curvature descent method]] is the first-order alternative the third result on this page is about.

What is open, as the sources state it: whether gradient descent without perturbation is slow when a local optimum lies in the initialization region ([[du2017gradient]], Section 6); whether the perturbation can be removed at all; and, from the other side, the hypothesis [[panageas2016gradient]] states in its conclusion, that in settings of interest the region of attraction of each local minimum is proportional to its quality, which no result on this page proves.