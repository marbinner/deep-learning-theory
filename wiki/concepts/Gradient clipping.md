---
type: concept
aliases: [Gradient norm clipping]
summary: Shortening the gradient to a fixed norm whenever it exceeds a threshold, and what theory says about when the shortened step helps training.
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Stochastic gradient descent (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Clipping the gradient to a fixed norm bounds how far one step can move: in the analyses on this page it buys speed when the local smoothness grows with the gradient, and with estimated gradients it leaves a bias that the step size cannot remove.

**Gradient clipping** replaces the gradient of a step by a vector of norm at most a threshold $c$, keeping its direction. It is one line of code and one extra hyperparameter, and it is standard in the training of recurrent networks and language models, where a single unusually large gradient can otherwise throw a run off its trajectory. The rule is old — [[pascanu2013difficulty]] present it as a way to deal with exploding gradients in recurrent networks, and attribute the element-wise version to Mikolov's thesis — and it has since been analysed as a step-size rule. The analyses on this page are about arbitrary differentiable objectives rather than networks, and they divide on one point: with exact gradients clipping only shortens the early phase, while with minibatch gradients it introduces a bias that no step size removes.

## Intuition

A gradient step moves the parameters by $\eta$ times the gradient, so its length is proportional to the norm of the gradient. Where the objective curves sharply, a step chosen for the typical curvature overshoots, and the next gradient can be larger still. Clipping caps the length of the step at $\eta c$: below the threshold the step is an ordinary gradient step, and above it the step keeps the direction of the gradient but has a fixed length. The same update can be read as gradient descent with the step size $\eta \min\{1, c/\lVert g_t \rVert\}$, which depends on the gradient of the moment; [[pascanu2013difficulty]] describe it in exactly this way, as adapting the learning rate to the instantaneous gradient rather than to statistics collected over past steps.

What the cap buys depends on where the large gradients come from. If the objective is smooth with one constant, a large gradient means the parameters are far from a stationary point, and shortening the step only slows the approach; the same constant sets a step size that is safe everywhere. The case the analyses are built for is different: the local smoothness itself grows with the gradient, so there is no one constant that is both safe where the gradient is large and fast where it is small. A fixed step size then has to be chosen for the worst place the run visits, while a clipped step measures the place it is in; this is the distinction that [[zhang2020why]] build their smoothness condition on (Section 2).

## The smallest model that shows it

The smallest objective on which clipping does something visible is a one-dimensional quadratic, whose gradient is proportional to $\theta$ and whose curvature is the same constant everywhere. From an initialization far from the origin every step is clipped, so the iterate moves towards the origin by at most $\eta c$ per step; the number of steps to arrive is at least the initial distance divided by $\eta c$. Once the gradient is below the threshold the step is an ordinary gradient step and the convergence is linear. [[koloskova2023revisiting]] use this observation to explain the extra term that clipping adds to the rate for strongly convex objectives (Section 2.3): the clipped phase cannot forget the initial condition linearly, and the threshold sets how long it lasts.

That example shows the mechanism but not why the mechanism is needed, because the curvature there is the same everywhere. A simple objective whose curvature is not bounded by one constant is a cubic. [[zhang2020why]] observe that a polynomial of degree at least three, such as $\theta \mapsto \theta^3$, is $(L_0,L_1)$-smooth for some constants and is not smooth with any global constant (Lemma 2): its second derivative grows without bound, while a bound of the form $L_0 + L_1\lVert \nabla_\theta \mathcal{L} \rVert$ can grow with it. A theorem stated under a global Lipschitz bound does not apply to such an objective at all, and a fixed step size has to be small enough for the largest curvature the run reaches.

The two examples also mark the two ways the sources on this page use clipping. On the quadratic, clipping is a cost: [[koloskova2023revisiting]] show that the clipped phase does not forget the initial condition linearly and adds an overhead that does not decrease with the target accuracy (Theorem 2.5). On an objective whose smoothness grows with the gradient, it is the difference between a rate that depends on the largest gradient and one that does not, which is the content of the comparison below.

## Formal statement

The object of the page is the update rule, which the wiki states once and every result below assumes.

![[Gradient clipping (definition)]]

The first analysis is for exact gradients. Its point is that the threshold affects only the term of order one over the number of steps, so that for a threshold above the target accuracy clipping costs at most a constant factor ([[koloskova2023revisiting]], Theorem 2.1 and the remark after it).

![[Clipped gradient descent matches unclipped gradient descent up to a higher-order term]]

The second analysis is for minibatch gradients, where the clipped vector is an estimate and clipping it is not the same as clipping the gradient it estimates. The bound of [[koloskova2023revisiting]] has a term that does not vanish with the step size.

![[Clipped stochastic gradient descent converges to a neighbourhood set by the noise and the threshold]]

That term is not an artefact of the analysis: [[koloskova2023revisiting]] construct objectives on which the fixed points of clipped stochastic gradient descent are away from the stationary points of the objective, with a distance set by the noise scale and the threshold.

![[Clipping with a threshold at most twice the noise scale leaves fixed points away from the stationary points]]

The comparison that explains why clipping is called an adaptive method is between clipped gradient descent and gradient descent with a fixed step size, on objectives whose curvature grows with the gradient. There the bound of [[zhang2020why]] for the clipped algorithm does not contain the largest gradient on the sublevel set, while every fixed-step gradient descent needs a number of steps that grows with it.

![[Clipped gradient descent can be arbitrarily faster than gradient descent with a fixed step size]]

No model system or architecture is named, because there is none to name: the results of [[zhang2020why]] and [[koloskova2023revisiting]] are about a differentiable objective with the stated smoothness. What they do not say is how a network's objective behaves; that is what the experiments below measure.

## Evidence and limits

The empirical case for clipping began with recurrent networks. [[pascanu2013difficulty]] clip the norm of the gradient when it exceeds a threshold and report that clipping lowers the test error on all three polyphonic music datasets and on character-level language modelling on Penn Treebank, and the training error on most of them (Section 4 and Tables 1 and 2); they read the improvement of both errors as evidence that clipping solves an optimization problem rather than acting as a regularizer. On their synthetic temporal-order task, clipping improves the success rate as long as the vanishing-gradient problem is not the one that binds (Section 4.1 and Figure 7).

The theory that explains the gain is later and is stated for objectives whose local smoothness grows with the gradient. [[zhang2020why]] estimate the local smoothness along training runs of an AWD-LSTM on Penn Treebank and a ResNet20 on CIFAR-10, and report that it varies greatly and is positively correlated with the gradient norm, strongly so in language modelling and not in the default ResNet training (Section 2 and Figures 1 to 3); they also report that clipping accelerates the training loss in both settings and that the ResNet20 reaches 95.2 per cent test accuracy in 200 epochs (Introduction and Section 5; Figure 4). These are measurements on those two runs, not a theorem that a network's objective meets the smoothness condition, and the paper says so, proposing the linear form as a simplification (Remark 1).

The guarantees have two limits that matter for practice. Both the step size and, in the comparison, the threshold are set from constants $L_0$ and $L_1$ that the analyses take as given rather than estimate for a network, so the theorems are about a tuned algorithm. And with minibatch gradients the first term of the bound, of order the noise scale or the noise scale squared over the threshold, does not go away: [[koloskova2023revisiting]] show that it is attained by constructed objectives (Theorems 3.1 and 3.2). The source's own experiments, on logistic regression and a quadratic with chi-squared noise, show that a smaller threshold allows a larger step size and that the bias persists as the step size falls (Section 4 and Figures 1 and 2).

None of the statements on this page is about generalization, and none names a network. The evidence that clipping helps a deep network train is the experiments of [[pascanu2013difficulty]] and [[zhang2020why]], and the theory says why a step-size rule of this shape can help an objective whose smoothness varies, not that a particular network's objective does.

## Relation to other ideas

Clipping is a step-size rule, so it sits beside the other ways of choosing a step. [[zhang2020why]] show that clipped gradient descent is equivalent, up to a constant factor in the step size, to normalized gradient descent, whose step size is $\eta$ divided by the gradient norm plus a constant (Section 3.1); the two share the analysis. [[Adaptive gradient methods]] go further and scale each coordinate separately; the source says that its analysis covers clipping and leaves coordinate-wise learning rates to later work (Section 6).

The problem it was introduced for is [[Vanishing and exploding gradients]]: in a recurrent network the back-propagated gradient is a product of one factor per step, and a large product makes one update enormous. [[pascanu2013difficulty]] motivate clipping by exactly this product, and the orthogonal-recurrent construction of [[arjovsky2016unitary]] is an architectural alternative that the authors say makes tricks such as clipping unnecessary. The two are different answers to the same failure: one conditions the recurrence, the other bounds the step.

The bias that clipping introduces with stochastic gradients connects it to [[Heavy-tailed gradient noise]]. The bounded-variance condition that [[koloskova2023revisiting]] use allows gradients that are unbounded with small probability, which is a regime in which clipping is used, and their lower bounds say that in that class no threshold gives exact convergence for every objective: for any threshold $c \le 2\nu$ there is a function whose clipped-SGD fixed points are away from the stationary points (Theorems 3.1 and 3.2). The same per-example clipping is what enforces the bounded gradients that a differential-privacy guarantee needs, and the source extends its analysis to that algorithm (Section 3.3).
