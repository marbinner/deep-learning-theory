---
type: model
summary: "A linear predictor whose coefficients are products of weights, the simplest model with a rich regime."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A diagonal linear network is linear in its input and quadratic in its parameters, so a model as simple as linear regression — "perhaps the simplest non-trivial $D$-homogeneous model for $D>1$", in the words of its source — can be trained on a squared loss in a non-convex parameterization whose gradient flow the theory solves exactly: trained by gradient flow on the squared loss, it reaches the minimum of an explicit penalty among the interpolants, and the scale of the initialization moves that penalty between the smallest $\ell_2$-norm and the smallest $\ell_1$-norm solution.

**Diagonal linear network** names the linear predictor whose coefficients are products of weights: a hidden unit $j$ takes the input coordinate $x_j$ through a weight, and the output through a second weight, so the prediction is a sum over coordinates of a product of two weights times $x_j$. Nothing about it is hard as a function: every exact fit predicts identically on the training inputs, and the whole question is which one training reaches. That question has an exact answer here: at a large initialization scale the model selects the kernel solution, at a small one a sparse solution that no kernel's norm selects ([[woodworth2020kernel]], Section 4), and the wiki page [[Lazy and rich regimes]] places it at the boundary of the two regimes. [[woodworth2020kernel]] studies it as its "width-1" model; in the matrix factorization of its Section 6 the width and the scale enter together through $\sigma\sqrt{k}$, and the width alone can bring the model into the kernel regime even when $\sigma \to 0$.

## Definition

![[Diagonal linear network (definition)]]

The definition writes the model as the two-weight "unbiased" model of Equation (3): for each coordinate, the difference of the squares of two weights, $w_+$ and $w_-$. The source describes the same model as the network one would draw: a "standard" diagonal linear network has $d$ hidden units, unit $j$ connected to the single input $x_j$ by a weight $u_j$ and to the output by a weight $v_j$, so the prediction is $\sum_j u_j v_j x_j$ with a product of weights as its coefficient.

> [!notation]
> - $u$, $v$ — the input and output weights of one hidden unit of the network the model draws, each a real number; the coefficient of $x_j$ is the product of the two weights of unit $j$.
> - $r^\star$ — the number of nonzero entries of the target coefficient vector.
> - $\omega$ — in $\sigma = \omega(1/\sqrt{k})$, the growth class: the product $\sigma \sqrt{k}$ tends to infinity.
> - $\mu$ — the scale that survives the width limit: $\mu^2 = \frac{1}{2}\lim_{k\to\infty}\sigma(k)\sqrt{k}$, the parameter of the penalty $Q_\mu$ that Theorem 4 characterizes.

The two forms are equivalent under gradient flow on the squared loss when the two weights of a unit start at the same magnitude: the magnitudes then stay equal and the signs never flip, so the product obeys the dynamics of the square ([[woodworth2020kernel]], Appendix B). The two-weight form has a second reason to exist: with $w_+(0) = w_-(0)$ the model starts at zero output without starting at the saddle point where all weights are zero.

Two facts about the shape decide everything below. The model is $2$-homogeneous in its parameters, so scaling them scales the output by the square, and its tangent kernel at initialization is $8\alpha^2$ times the inner-product kernel of the inputs: a scaling of the standard kernel, whose norm is proportional to the squared $\ell_2$ norm of the coefficient vector ([[woodworth2020kernel]], Section 4). And it has $2d$ parameters for a linear predictor with $d$ coefficients, so it interpolates whenever $n < d$; the selection among interpolants is the whole content.

## Why theory uses it

- **The implicit bias is computed, not conjectured.** The model is, in the words of its source, "perhaps the simplest non-trivial $D$-homogeneous model for $D>1$", chosen "for studying the role of scale of initialization because it already exhibits distinct and interesting kernel and rich behaviors, and we can also completely understand both the implicit regularization and the transition between regimes analytically" ([[woodworth2020kernel]], Section 4). Both ends and the path between them are theorems, below.
- **It separates the two ends of the spectrum with one knob.** The scale of the initialization is the knob the source studies: the model has fixed width, and the function class is the same at every scale, so the only change is the scale. [[Lazy and rich regimes]] uses this model as the smallest setting that shows the whole transition; [[Limitations of the kernel regime]] uses its two ends to exhibit interpolants with different sample complexity.
- **The selection is not a distance in parameter space.** The natural guess, that gradient flow minimizes the Euclidean distance from the initialization among the interpolants, fails: the penalty $Q_\alpha$ that the flow selects differs from the penalty that the distance-from-initialization solution would select, and at the small-scale limit the two approach the $\ell_1$ norm at different rates — exponentially versus polynomially in the scale — while at the large-scale limit their limiting behavior matches ([[woodworth2020kernel]], Section 4, "Explicit Regularization"). The source draws the conclusion itself: the bias of gradient descent and the transition from the kernel regime to the rich limit "is more complex and subtle than what is captured simply by distances in parameter space".

## What it reproduces

The main result: at every scale of the initialization, the interpolant that gradient flow reaches is the minimizer of an explicit penalty over the interpolants, and the penalty interpolates between the two norms.

![[The scale of the initialization sets the implicit bias of a diagonal linear network]]

At a large initialization scale the argument of the coordinate function is small and the penalty is proportional to the squared $\ell_2$ norm, so the limit is the minimum $\ell_2$-norm interpolant — the kernel-regime solution, the one the tangent kernel at initialization selects. At a small scale the argument is large and the penalty is proportional to the $\ell_1$ norm, so the limit is the sparsest interpolant — a bias that is not the norm of any kernel, the source notes. The second theorem quantifies the transition, and it is asymmetric: a polynomially large scale already reaches the $\ell_2$ solution to any accuracy, while an exponentially small scale in the dimension is needed for the $\ell_1$ one.

The two ends part company in what they can learn. On a sparse target with $r^\star$ nonzero coefficients, drawn as in [[sparse target coefficients]], the $\ell_1$ interpolant of the rich limit generalizes from $n = \Omega(r^\star \log d)$ samples while the $\ell_2$ interpolant of the kernel regime needs $n = \Omega(d)$ ([[woodworth2020kernel]], Section 4). The same source measures the crossover in simulation: near the sample size where the $\ell_1$ solution starts to generalize, the usable scale must be extremely small, and just above it a much larger scale still generalizes (Figure 1(c) of [[woodworth2020kernel]]).

Two more knobs move the transition, in the same model family. Raising each weight to a $D$-th power, which makes the model $D$-homogeneous like a depth-$D$ network, leaves the two limits unchanged and makes the transition itself faster:

![[A diagonal linear network of depth D reaches the same two limits as its depth two version]]

Widening the model — giving each input coordinate its own set of $k$ hidden units, the wide parallel network — makes the width and the scale enter together: the relevant quantity is the scale of the lifted model, $\sigma\sqrt{k}$, which is $\sqrt{k}$ times the scale of the actual predictor, and a wide model stays in the kernel regime even while its own weights go to zero — for diagonal or, more generally, commutative measurements Theorem 4 characterizes the implicit bias through $\mu$, where $\mu^2 = \frac{1}{2}\lim_{k\to\infty}\sigma(k)\sqrt{k}$; for non-commutative measurements only the extreme $\sigma = \omega(1/\sqrt{k}) = o(1)$ is proved to lead to the kernel regime (Theorem 5 and Corollary G) ([[woodworth2020kernel]], Section 6). The source's Conclusion states that reaching the rich limit requires an even smaller initialization for large $k$ ([[woodworth2020kernel]], Conclusion).

## What it leaves out

- **The function class is trivial.** Every exact fit is the same predictor on the training inputs and the model is linear, so the model says nothing about feature learning in a nonlinear network. What it shows is that the parameterization alone changes which interpolant gradient methods select.
- **The theorems assume convergence.** The statements are about gradient flow that reaches an exact fit; whether it does is assumed, not proved, and the source says proving it "is challenging and is not our focus" ([[woodworth2020kernel]], Section 2). The statements say nothing about how long the flow takes: the source notes that all weights at zero is a saddle point, so an exponentially small scale — the one the sparse limit needs — makes escape from near zero slow ([[woodworth2020kernel]], Section 4).
- **The algorithm is one.** Gradient flow on the squared loss with no penalty added to the objective; the source of this model studies gradient flow for it, "gradient descent with infinitesimally small stepsize" ([[woodworth2020kernel]], Section 2). Stochastic gradients and finite step sizes are not treated for this model; the matrix-factorization paper of this change extends its statement to subsets of measurements "such as in stochastic gradient descent" and discusses finite step sizes, for its own model ([[gunasekar2017implicit]], Section 4).
- **The deep-network evidence is empirical.** The transition is demonstrated in deep ReLU networks — synthetic regressions, MNIST, CIFAR-10 — but only by experiment, and in every experiment the models with the standard He initialization ($\alpha \approx 1$) achieve good test error and are just about to enter the kernel regime ([[woodworth2020kernel]], Section 7).
- **The exact solution of the intermediate regime is the model's, not the field's.** The penalty $Q_\alpha$ is computed for the diagonal model; for non-commutative matrix factorization the rich limit itself is, in the source's words, conjectural, and the analysis of the intermediate regime "even harder" ([[woodworth2020kernel]], Section 6). The [[Matrix factorization]] page collects what is proved there.

## See also

- [[Deep linear network]] for the product of full weight matrices, where the same question is about the order in which singular modes are learned.
- [[Matrix factorization]] for the wide and non-commutative version of the same selection problem.
- [[Lazy and rich regimes]] for the spectrum this model sits at the boundary of, and [[Implicit bias of gradient descent]] for the general phenomenon.
- [[Linear regression]] for the directly parameterized problem this model lifts, whose gradient flow from zero reaches the minimum-norm solution that the large-scale limit of this model reproduces.
