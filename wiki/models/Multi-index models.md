---
type: model
summary: "Targets that depend on the input only through a few unknown directions, a small setting in which a network must learn a representation before it can fit the target."
home:
  - "[[Feature learning]]"
  - "[[Model systems]]"
aliases: [Multi-index model]
prerequisites: ["[[Single-index models]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A multi-index model is a target that depends on the input only through a few unknown directions, and a small setting in which a network has to learn those directions before it can fit the target. Gradient descent on a two-layer network can learn them, with a sample size that falls from a power of the dimension towards the information-theoretic bound as the first layer is trained for longer, up to an optimal number of steps.

A **multi-index model** is a regression target whose labels depend on the input only through its projection onto a low-dimensional subspace: $f^\star(x) = g(Ux)$ for a link function $g$ and a matrix $U$ whose $r$ rows are orthonormal, with $r$ much smaller than $d$. It generalizes the [[Single-index models|single-index model]], where $r = 1$, and the object a network has to learn is a subspace of directions rather than one direction. The link $g$ is unknown and may be arbitrary; the results below restrict it to a polynomial or to a Hermite series. What makes the model tractable is that once the subspace is known, the target is a function of $r$ variables, and a network of width polynomial in $r$ can fit it, as the results below make precise ([[damian2022neural]], [[zhang2026neural]]).

The page states what is proved for two-layer networks trained in stages: that the first layer learns the index subspace, how many samples that costs, and how the cost depends on how long the first layer is trained. It then gives two kinds of exact results for networks whose width stays fixed while the dimension grows: limit equations for the whole learning curve, and a set of directions that training on a reused sample does not find quickly. This page cites no result for a deep network.

> [!notation]
> - $r$ — the number of orthonormal directions on which the target depends.
> - $\mathcal{U}$ — the index subspace of the target, the span of its directions.

## Definition

![[Multi-index model (definition)]]

The unknown includes the subspace $\mathcal{U}$ spanned by the index directions, not only the link on top of it. A learner that fits the link on directions outside $\mathcal{U}$ has not learned the target, however well it fits the sample; and when the link is the quadratic Hermite polynomial of the projection, only the subspace can be identified, not the individual directions within it.

The wiki states two target-side conditions for results on this model. [[Low-degree polynomial target on a low-dimensional subspace]] restricts the link to a polynomial of degree $p_1$ in $r$ linearly independent directions, and [[Orthogonal multi-index target]] restricts it to a Hermite series that starts at degree 2 with a next non-zero term at degree $L_1 \ge 3$, on orthonormal directions. The first is the target of the results that learn the subspace, the second the target of the result that separates the individual directions.

## Why theory uses it

- **The representation is a linear subspace, and it can be written down.** The unknown directions alone account for $r d$ parameters, and [[zhang2026neural]] states that the information-theoretic sample complexity of learning the target is $\Theta(d)$, citing the lower bounds behind it. A model in which the target has a nameable low-dimensional structure and a known information-theoretic price is the natural place to ask what a gradient method actually costs.
- **The link's structure sets the cost.** A single-index target is learned by online SGD at a rate governed by its information exponent, and a multi-index target inherits the question for each direction. [[ren2024learning]] shows why the lowest-order term is not enough: when the link's first non-zero Hermite coefficient is at degree 2, rotational invariance leaves only the subspace identifiable, and a higher-degree term is what makes the individual directions distinguishable.
- **Kernel methods pay for the degree.** For inputs uniform on the sphere, a rotationally invariant kernel method with $n \le d^{k+1-\gamma}$ samples fits a target only up to its components of degree $k$, and the rest stays in the error ([[ghorbani2021linearized]], Theorem 3). On a degree-$p_1$ polynomial target this is a sample size of order $d^{p_1}$, against the $d^2$ and near-$d$ bounds below.

![[Kernel methods need polynomially many samples in the degree of the target]]

## What it reproduces

**The subspace from one step.** [[damian2022neural]] trains a two-layer ReLU network with one large gradient step on the first layer and gradient descent on the output layer. On a degree-$p_1$ polynomial target with $r$ relevant directions, the first step aligns the first-layer weights with the principal subspace, and the output layer then fits the link on the recovered $r$-dimensional subspace. The sample size is $n \gtrsim d^2 r + d r^{p_1}$ and the width need only be $r^{p_1}$, while the paper says a kernel method needs $d^{p_1}$ samples for the same target.

![[Gradient descent on a two-layer network learns a low-degree polynomial target]]

**The individual directions from a longer first stage.** [[ren2024learning]] trains a two-layer network by online SGD on the first layer and then fits the output layer by ridge regression. The target is the orthogonal multi-index model whose link has a quadratic and a higher-order Hermite component, and the result is that each ground-truth direction has a neuron converged to it, with near-linear sample complexity in the ambient dimension.

![[Online SGD recovers the directions of an orthogonal multi-index target]]

The two stages do different work: the quadratic component finds the subspace, and the higher-order component breaks the rotational symmetry that hides the individual directions. That is the mechanism [[ren2024learning]] gives for its target condition, and it is why the result is stated for a link with a term above degree 2.

**Near the information-theoretic limit.** [[zhang2026neural]] trains the first layer for $T_1$ steps and the output layer on a second dataset, for a generic polynomial multi-index model whose loss has a non-degenerate second-order matrix at the target. When $T_1$ grows as $\sqrt{\log d}$, the sample size is $\tilde\Theta(d)$, the width is $d^{o_d(1)}$, the total time is $\tilde\Theta(d^2)$, and the risk is $o_d(1)$ with high probability. The source says that at $T_1 = 1$ it recovers the $d^2$ sample size of the one-step result, and that the improvement needs a first stage longer than a constant number of steps.

![[Gradient descent on a two-layer network learns a generic multi-index model near the information-theoretic limit]]

The optimal first-stage time balances two effects that [[zhang2026neural]] describes: too few steps leave finite-sample noise in the features, and too many collapse them onto the leading direction and lose the weakest one.

**The whole learning curve, at a fixed width.** If the number of hidden units stays fixed while the dimension grows, the overlaps of the units with the index directions and with each other follow a closed differential equation under online SGD. Both layers may be trained together. The inputs need not be Gaussian, if their coordinates are independent and neither the weights nor the index directions concentrate on a few of them.

![[The closed equations of online SGD do not depend on the noise distribution for spread-out weights]]

The equations hold for order $d$ steps. They say how overlaps grow once they are there, and not how a random start leaves the point of zero overlap when that takes longer. Momentum, Adam and Muon obey equations in the same overlaps, and SGD that passes many times over one sample obeys a mean-field process with memory. [[Effective dynamics of summary statistics]] sets these results side by side.

**Directions that a reused sample does not teach quickly.** Some directions of the target have a projection whose mean is zero given the label and the rest of the target's directions. The largest set of this kind is the [[Hard subspace of a multi-index target|hard subspace]]. Full-batch gradient descent on the first layer does not find them in any fixed number of steps, at any ratio of examples to dimensions.

![[Gradient descent on a reused sample stays uncorrelated with the hard directions for any fixed number of steps]]

What the sample ratio does change is the curvature. Above a ratio that can be computed, the Hessian of the training loss has a negative direction along the hard subspace ([[The training Hessian gains a negative direction along a hard feature above a critical sample ratio]]). That gradient descent then follows this direction is a hypothesis, which simulations of phase retrieval support ([[Phase retrieval by gradient descent begins to succeed near the predicted Hessian threshold]]).

## What it leaves out

- **The data.** The three results about networks trained in stages take standard Gaussian inputs, and the kernel bound takes inputs uniform on the sphere. [[damian2022neural]] and [[zhang2026neural]] use a polynomial target, and [[zhang2026neural]] states that its link must have no generative-staircase structure, a condition it formalises as the full rank of the second-order matrix under the loss. The limit equations at fixed width allow other laws of the noise, but still ask for independent coordinates. Real data is outside all of them, and links that are not a low-degree polynomial are outside [[damian2022neural]] and [[zhang2026neural]], though [[ren2024learning]] allows a general Hermite series, provided its quadratic and one higher-degree coefficient are non-zero.
- **The directions must be orthogonal, or nearly so.** [[ren2024learning]] assumes orthonormal directions and says the task is hard when they are not near-orthogonal; it conjectures that a hierarchical structure across orders would let online SGD learn them sequentially. [[damian2022neural]] needs linearly independent directions and a non-degenerate expected Hessian, and proves a correlational statistical-query bound for the single-index polynomials that violate it, which the paper reads heuristically as a sample-size bound of order $d^{p_1/2}$.
- **The loss is part of the condition, not a free choice.** [[zhang2026neural]] needs the second-order matrix of the loss at the target to have rank $r$; it reports a target for which the square loss is degenerate and the Huber loss is not, so for that target the choice of loss decides whether the directions are found.
- **The training is layered, not joint.** [[damian2022neural]] trains one step on the first layer and then the output layer, and names joint training as future work. [[zhang2026neural]] trains the layers one after the other on independent datasets. Neither result covers training both layers together, and neither covers a network with more than one hidden layer. The limit equations do cover both layers of a two-layer network trained together by online SGD, but they are equations for the overlaps and not a guarantee that the directions are found.
- **The dependence on the dimension is not tight.** The information-theoretic cost is of order $d$, the one-step result gives $d^2 r + d r^{p_1}$, and the longer first stage gives $\tilde\Theta(d)$ only under its generic condition. The gap between the one-step bound and its own lower bound, which rules out only $n \le d$, is stated as open by [[damian2022neural]].
- **Nothing is proved about the link's approximation by a finite network.** The results bound the risk of a network of a stated width, not the number of units a given accuracy needs in practice, and two of the three are asymptotic in $d$.
