---
type: concept
summary: "In the diagonal linear network, the scale of the initialization moves the implicit bias of gradient flow between the minimum Euclidean norm and the minimum l1 norm, and stochastic gradient flow shifts it further towards sparsity."
home: "[[Generalization]]"
prerequisites: ["[[Linear regression]]", "[[Implicit bias]]"]
frameworks: []
models: ["[[Diagonal linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In the diagonal linear network, gradient flow on the squared loss reaches the interpolant that minimizes an explicit penalty, and the scale of the initialization moves that penalty between the squared $\ell_2$ norm at large scale and the $\ell_1$ norm at small scale; stochastic gradient flow reaches the same penalty at an effective scale that stochasticity shrinks, which makes the selected solution sparser still.

**Implicit bias in diagonal linear networks** is the study of which of the many interpolants of a linear regression problem a gradient method reaches when the regression coefficients are written as products of weights. The [[Diagonal linear network (definition)|diagonal linear network]] is the model where this question has a complete answer: it is linear in its input, so every exact fit predicts identically on the training data, and it is quadratic in its parameters, so the loss is non-convex and the selection is made by the optimization alone. The scale of the initialization is the knob that moves the selection ([[woodworth2020kernel]]), and the whole trajectory of the small-scale limit is described by a second result ([[pesme2023saddle]]). The model matters because it separates the two ends of the spectrum the field discusses — the [[Lazy and rich regimes|kernel regime and the rich regime]] — in one family with one knob, and because its answers are theorems rather than conjectures. This page collects what is proved for it and what remains open.

## Intuition

The model has $2d$ parameters for a linear predictor with $d$ coefficients: each coordinate of the prediction is the difference of the squares of two weights, $w_{+,j}^2 - w_{-,j}^2$, times the input coordinate $x_j$. Two facts about this shape decide everything.

The first is that the model is $2$-homogeneous: scaling the parameters scales the output by the square, and the tangent kernel at initialization is $8\alpha^2$ times the inner-product kernel of the inputs, a scaling of the standard kernel whose norm is proportional to the $\ell_2$ norm of the coefficient vector ([[woodworth2020kernel]], Section 4). At a large initialization the weights barely move relative to their scale, the kernel stays at its initial value, and training behaves like kernel regression — which selects the smallest $\ell_2$-norm interpolant. At a small initialization the tangent kernel is small and the weights must grow by orders of magnitude to fit the data; the kernel changes along the way, and the solution is selected by something else. The scale of the initialization, not the width, is what decides between the two ends ([[woodworth2020kernel]], Section 3); [[Lazy and rich regimes]] places the model at the boundary of the two regimes.

The second is that writing a coefficient as a difference of squares, rather than as a single square, lets the model start at zero output — both halves of the parameters at the same value — without starting at a saddle point ([[woodworth2020kernel]], Section 4). The two forms of the model, the difference of squares and the product of two weights of a drawn network, are equivalent under gradient flow when the two weights of a unit start at the same magnitude: the magnitudes stay equal and the signs never flip ([[woodworth2020kernel]], Appendix B).

What the flow selects is not the interpolant nearest the initialization in parameter space. The penalty that the gradient flow limit minimizes differs from the penalty that the distance-from-initialization solution would minimize, and at the small-scale limit the two approach the $\ell_1$ norm at different rates, exponentially against polynomially in the scale ([[woodworth2020kernel]], Section 4, "Explicit Regularization"). The source draws the conclusion itself: the bias of gradient descent "is more complex and subtle than what is captured simply by distances in parameter space".

## The smallest model that shows it

The smallest model that shows the phenomenon is the model itself: the [[Diagonal linear network (definition)|diagonal linear network]], with the squared parameterization

$$f(x;\theta) = \sum_{j=1}^{d} \bigl( w_{+,j}^2 - w_{-,j}^2 \bigr) x_j ,$$

trained by gradient flow on the squared loss from the uniform initialization $w_+(0) = w_-(0) = \alpha \mathbf{1}$, in the underdetermined regime $n \ll d$ where infinitely many interpolants exist. The source calls it "perhaps the simplest non-trivial $D$-homogeneous model for $D>1$", chosen because "we can also completely understand both the implicit regularization and the transition between regimes analytically" ([[woodworth2020kernel]], Section 4).

Two worked points make the selection concrete.

- **The two ends are different norms.** The large-scale limit is the minimum $\ell_2$-norm interpolant, the kernel solution; the small-scale limit is the minimum $\ell_1$-norm interpolant, a sparse solution that is not the norm of any reproducing kernel Hilbert space ([[woodworth2020kernel]], Section 4). The same function class, the same loss, the same algorithm: only the scale changed.
- **The ends part company in what they can learn.** On a sparse target with $r^\star$ nonzero coefficients, drawn as in [[Sparse target coefficients]], the $\ell_1$ interpolant of the rich limit generalizes from $n = \Omega(r^\star \log d)$ samples, while the $\ell_2$ interpolant of the kernel regime would not generalize at all with that sample size and needs $n = \Omega(d)$ ([[woodworth2020kernel]], Section 4, "Generalization").

The transition between the ends is not symmetric. A polynomially large initialization scale already reaches the $\ell_2$ solution to any accuracy, while reaching the $\ell_1$ solution needs a scale that is exponentially small in the dimension — and the source proves that for $Q_\alpha$ to be proportional to the $\ell_1$ norm simultaneously for every unit vector, the scale must be exponentially small ([[woodworth2020kernel]], Theorem 2 and Lemma 2). The point of zero parameters is a saddle, so an exponentially small initialization also makes escape from near zero slow: the source states a tension between generalization and optimization, and its deep-network experiments find the standard He initialization, $\alpha \approx 1$, just about to enter the kernel regime with good test error ([[woodworth2020kernel]], Sections 4 and 7).

## Formal statement

The selection among interpolants at every scale is a theorem, not a limit statement only.

![[The scale of the initialization sets the implicit bias of a diagonal linear network]]

The penalty $Q_\alpha$ interpolates between the two norms as the scale varies: at large scale its argument is small and it is proportional to the squared $\ell_2$ norm, at small scale its argument is large and it is proportional to the $\ell_1$ norm. The theorem assumes that the gradient flow converges to an exact fit; whether it does is assumed, not proved ([[Convergence to a global minimum that fits the data]]).

Two further directions change the picture without changing the two ends. Raising each weight to the $D$-th power, which makes the model $D$-homogeneous like a depth-$D$ network, leaves the limits unchanged and makes the transition faster: at $D \ge 3$ the scale needed to approximate the $\ell_1$ solution is polynomial in the dimension rather than exponential ([[woodworth2020kernel]], Section 5).

![[A diagonal linear network of depth D reaches the same two limits as its depth two version]]

In the limit of a vanishing initialization the whole trajectory is described: the flow jumps from saddle to saddle of the training loss, each saddle a partial fit of the data on a subset of the coordinates, and ends at the minimum $\ell_1$-norm solution.

![[Saddle-to-saddle dynamics in a diagonal linear network]]

Each visited point is a constrained minimizer of the loss ([[The saddles of a diagonal linear network are sparse constrained minimizers]]), and when the design matrix satisfies a restricted isometry property and the target's coordinates are separated by a gap, the process takes one jump per nonzero coordinate of the target, in decreasing order of magnitude ([[A diagonal linear network activates the coordinates of a sparse target in decreasing order of magnitude]]). The trajectory page [[Saddle-to-saddle dynamics]] collects these results and the deep-network evidence around them.

The algorithm can also change. Stochastic gradient flow — the continuous-time version of stochastic gradient descent, with the diffusion matched to the covariance of its noise — reaches the same family of penalties but at an effective scale that the stochasticity shrinks, so the selected solution is sparser than the deterministic flow's at the same initialization.

![[Stochastic gradient flow makes the implicit bias of a diagonal linear network sparser]]

The effective scale is random and set by the integral of the training loss along the trajectory: the slower the loss converges, the sparser the solution. The source proves convergence with high probability rather than assuming it, and in its simulations gradient descent initialized at the effective scale of a stochastic run converges to the same solution as that run ([[pesme2021sgd]], Sections 3 and 5).

## Evidence and limits

What is proved and where it stops:

- **The theorems assume convergence.** The statements about $Q_\alpha$ hold for gradient flow that reaches an exact fit; whether it does is assumed, and the source says proving it "is challenging and is not our focus" ([[woodworth2020kernel]], Section 2). The saddle-to-saddle theorem of [[pesme2023saddle]] is different: it proves the convergence of the accelerated iterates to the limiting process, but in the limit of a vanishing initialization and with no rate.
- **The function class is trivial.** Every exact fit is the same predictor on the training inputs and the model is linear, so the model says nothing about feature learning in a nonlinear network. What it shows is that the parameterization and the initialization scale alone change which interpolant gradient methods select.
- **The small-scale limit is hard to reach.** The scale that approximates the $\ell_1$ solution at depth two is exponentially small in the dimension, and the source reads this as an explanation for why the rich limit has been hard to demonstrate empirically in matrix factorization ([[woodworth2020kernel]], Section 4).
- **The deep-network evidence is empirical.** The transition is demonstrated in deep ReLU networks — synthetic regressions, MNIST, CIFAR-10 — but only by experiment, and in every experiment the models with the standard He initialization achieve good test error just about to enter the kernel regime ([[woodworth2020kernel]], Section 7).
- **The stochastic result is for the continuous-time flow.** The theorem of [[pesme2021sgd]] is for stochastic gradient flow whose diffusion matches the covariance of SGD, with a step size below an explicit bound that involves the largest eigenvalue of $X^\top X / n$ and the unknown $\ell_1$ norm of the minimum-$\ell_1$-norm interpolant (Section 3, "Step size"); the source models batch size one and states that mini-batches enter through an effective step size (Section 2.1). Its experiments are synthetic sparse regressions, not trained networks.
- **Width changes the picture in the wide version.** Giving each input coordinate its own set of hidden units makes the width and the scale enter together through $\sigma\sqrt{k}$: a wide model stays in the kernel regime even while its own weights go to zero. For diagonal or commutative measurements the implicit bias is characterized through a limit parameter; for non-commutative measurements only the extreme kernel scaling is proved, and the rich limit itself is, in the source's words, conjectural ([[woodworth2020kernel]], Section 6). The [[Matrix factorization]] page collects what is proved there.
- **The exact solution of the intermediate regime is the model's, not the field's.** The penalty $Q_\alpha$ is computed for the diagonal model; for matrix factorization the analysis of the intermediate regime is, in the source's words, "even harder" ([[woodworth2020kernel]], Section 6).

## Relation to other ideas

- [[Implicit bias of gradient descent]] is the general phenomenon this model instantiates; [[Implicit bias in matrix factorization]] is the wide, non-commutative version of the same selection problem, where the rich limit is still conjectural.
- [[Lazy and rich regimes]] is the spectrum the model sits at the boundary of, and [[Limitations of the kernel regime]] uses its two ends to exhibit functions that kernel methods need far more samples for.
- [[Saddle-to-saddle dynamics]] is the shape of the trajectory at the small-scale end, and the deep linear network is where the same question is asked about rank rather than sparsity.
- [[Minimum-norm interpolation]] is what the large-scale limit reproduces: the directly parameterized problem, whose gradient flow from zero reaches the minimum-norm solution that the $\alpha \to \infty$ limit of this model selects.
- [[Stochastic gradient descent]] and the benefit of its noise: the result of [[pesme2021sgd]] is a provable instance of the widespread observation that SGD finds solutions that generalize better than GD, and its mechanism — a loss integral that shrinks the effective initialization — is the one the source proves here; the source asks whether the loss integral also controls the difference of implicit regularization for more general architectures, and leaves it open.

What remains open, in the source's own words: proving convergence of the gradient flow to an interpolating solution for this model; the rich limit and the intermediate regime for non-commutative matrix factorization ([[woodworth2020kernel]], Sections 2 and 6); and whether the loss integral controls the difference of implicit regularization for more general architectures, and how the property adapts to log losses in classification ([[pesme2021sgd]], Section 6).
