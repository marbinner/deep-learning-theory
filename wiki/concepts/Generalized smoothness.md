---
type: concept
summary: "Objectives whose curvature is bounded by the size of the gradient, the condition under which clipping and adaptive methods are analysed."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Lipschitz gradient of the training objective]]"]
frameworks: []
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> When the curvature of an objective at a point is bounded by a function of the norm of its gradient there, a first-order method that keeps the gradient bounded along its run meets the same guarantees as on an objective with a Lipschitz gradient, at a step size and a rate set by that bound and not by a global constant; the condition is proved necessary in one form and measured, not proved, in another.

**Generalized smoothness** is the family of conditions on a training objective that bound the norm of its Hessian at a point by a function of the norm of its gradient there, in place of one constant that bounds the curvature everywhere. The standard condition, [[Lipschitz gradient of the training objective]], says that the gradient cannot change faster than a constant $U$ times the change in the parameters; that constant has to cover every point of the run, and a polynomial of degree three already fails it. [[zhang2020why]] measured along two training runs that the local smoothness varies greatly and grows with the gradient norm, and proposed the linear form $\lVert \nabla_\theta^2 \mathcal{L} \rVert \le L_0 + L_1 \lVert \nabla_\theta \mathcal{L} \rVert$ ([[Curvature growing at most linearly with the gradient norm]]) as the condition their analysis states; under it they proved that [[Gradient clipping (definition)|clipped gradient descent]] reaches a small gradient in a number of steps that does not contain the largest gradient of the run, while every fixed step size needs one that grows with it. [[li2023convex]] replaced the affine bound by an arbitrary non-decreasing function $\ell$, and showed that a method whose gradients stay bounded along its run has, on that run, the smoothness constant $\ell(G)$ and so the classical rates: [[Gradient descent (definition)|gradient descent]], its [[Stochastic gradient descent (definition)|stochastic version]] and an accelerated method all reach their usual guarantees at a constant step size, with no clipping. This page states the conditions, the results proved under them and what they do not say; the step-size rules that the first analysis was built to explain are on [[Gradient clipping]], and the adaptive optimizers analysed under the sub-quadratic form are on [[Convergence of Adam]].

## Intuition

The descent lemma is the engine of every convergence guarantee on a smooth objective, and it needs one constant: with a gradient that is Lipschitz with constant $U$, one step of size at most $1/U$ lowers the objective by at least a fixed multiple of the squared gradient norm. A constant that has to hold at every point of the run is expensive when the curvature is not the same everywhere: the step size is then set by the largest curvature the run visits, and the bound on the number of steps carries that same constant. An objective whose curvature grows with the gradient has no such constant, and the analysis has to be rebuilt rather than tightened.

The rebuild is to stop asking for a bound that holds everywhere and ask only for a bound that holds where the run is. The condition of generalized smoothness ties the curvature at a point to the gradient at that point, so the curvature is large exactly where the gradient is large; and a run that does not let the gradient grow past a constant $G$ never sees a curvature above $\ell(G)$. On the part of the parameter space that the run visits, the objective then behaves like one with a Lipschitz gradient of constant $\ell(G)$, and the classical analysis applies inside it. The two halves of the argument are the ones [[li2023convex]] set out: bound the objective along the trajectory, which a step small enough does, and turn that into a bound on the gradient by the condition itself; then the descent lemma holds with the constant $\ell(G)$ on every step.

The picture of the condition is a family of bounds rather than one. At $\ell(u) = U$ it is the Lipschitz gradient; at $\ell(u) = L_0 + L_1 u$ it is the affine form that the measurements motivated; at $\ell(u) = \Lambda_0 + \Lambda_\rho u^\rho$ with $\rho < 2$ it is the form under which the classical rates are recovered. The last has a limit of its own: the source proves that at $\rho = 2$ the bound on the gradient along a run need no longer exist, and it constructs $(2, \Lambda_0, \Lambda_2)$-smooth objectives on which every step size either fails to reach a stationary point or takes an exponential number of steps. The rate at which the curvature may grow with the gradient is therefore not a technical detail of the proofs; it decides whether a constant step size can work at all.

## The smallest model that shows it

A one-dimensional cubic shows that the condition is genuinely weaker, and that the difference is not a matter of constants. Take $\mathcal{L}(\theta) = \tfrac{1}{3}\theta^3$ on $\theta > 0$. Its gradient is $\theta^2$ and its second derivative is $2\theta$, so the curvature is unbounded and no constant $U$ bounds it: the objective is not $U$-smooth for any $U$. The gradient norm at a point is $\theta^2$, so the curvature $2\theta$ is bounded by $L_0 + L_1 \theta^2$ for $L_0 = 1$ and $L_1 = 2$, and the objective meets [[Curvature growing at most linearly with the gradient norm]]. [[zhang2020why]] prove the general statement, that a polynomial of degree at least three is $(L_0,L_1)$-smooth for some constants and is not smooth with any global constant (their Lemma 2).

> [!notation]
> - $c$ — the clipping threshold: the largest norm that a clipped step uses.

The same cubic shows why a fixed step size has to be slow. On it the gradient grows without bound as $\theta$ grows, so any run that starts far from the origin passes through parameters where the curvature is large, and the step size that is safe there is small; a [[Gradient clipping (definition)|clipped step]] of length $c$ instead moves by at most $c$ per step wherever it is, which is the mechanism the comparison below quantifies. What the cubic does not show is that a trained network's objective meets the condition: the source's evidence for that is a measurement on two runs, on [[The local smoothness measured on two training runs grows with the gradient norm]], and the linear form is chosen for simplicity rather than proved.

## Formal statement

The conditions are notes of their own, and the page states them in the order in which they weaken one another. The first is the standard one, the constant the rest replace:

![[Lipschitz gradient of the training objective]]

The second is the form the measurements motivated:

![[Curvature growing at most linearly with the gradient norm]]

The third is the general form, of which the first two are the cases $\ell$ constant and $\ell$ affine, and the one the rates below are stated for:

![[Sub-quadratic smoothness of the objective]]

The measurements that motivated the second are an observation of their own, and the page keeps them apart from the theorems that follow from the condition:

![[The local smoothness measured on two training runs grows with the gradient norm]]

The first result is the comparison that the condition was introduced for. Clipped gradient descent reaches a point of small gradient in a number of steps that does not contain the largest gradient of the run, while every fixed step size needs a number that grows with it:

![[Clipped gradient descent can be arbitrarily faster than gradient descent with a fixed step size]]

The later analysis removes the clipping and keeps the constant step size. On a non-convex objective, gradient descent with a step size chosen from the constants of the condition keeps its gradient bounded and reaches the classical average rate:

![[Gradient descent converges at the classical rate on a sub-quadratically smooth objective]]

With an unbiased gradient of bounded variance, the same is true of stochastic gradient descent, at a step size that decays with the number of steps and with probability at least one minus a failure probability:

![[Stochastic gradient descent reaches a stationary point of a sub-quadratically smooth objective under bounded noise]]

On a convex objective the accelerated method keeps its rate too, at a step size of order the inverse square of the effective smoothness bound:

![[Nesterov's accelerated gradient method keeps its rate on a sub-quadratically smooth convex objective]]

The three theorems above are the non-convex, stochastic and convex corners of one analysis, and the source states two further ones that this page does not embed: the convex and strongly convex rates for gradient descent, at a constant step size chosen from the same effective bound.

## Evidence and limits

The evidence for the condition is of two kinds and neither is a proof about a network. The measurement is [[The local smoothness measured on two training runs grows with the gradient norm]]: along an AWD-LSTM on Penn Treebank and a ResNet20 on CIFAR-10, the local smoothness estimated at the iterates rises with the gradient norm, strongly in the default language-modelling run and not at all in the default image-classification run, appearing when the models are trained with clipping and large learning rates. It is a correlation along one trajectory of each of two runs. The source's own Remark 1 says that a positive correlation between the two norms would suffice and that the linear relation is taken "for simplicity of exposition", and its account of why the two norms share factors, a computation on a deep linear network with quadratic loss, is offered as a conjecture.

What the theorems prove is bounded. Every one of them states a step size that is computed from the constants of the condition and from the initial gap: the effective smoothness bound $U_{\mathrm{sm}} = \ell(2G)$ of the three results above is a function of $G$, which is itself a function of $\ell$ and of the initial gap. They are therefore guarantees about an algorithm whose step size is tuned to the instance, and not about a default learning rate. [[li2023convex]] make the point themselves in reconciling their results with the lower bounds that were read as requiring adaptive step sizes: their constant step size depends on the initial sub-optimality gap through $G$, which the counterexample of Wang et al. (2022) does not allow, and in practice the step size is tuned after fixing the loss and the initialization, so it depends on the instance too (its Section 5.3). The gain of the adaptive methods, on their reading, is at most a constant factor, because gradient descent already attains the optimal rate on a non-convex objective.

The claims are about the gradient, not about the solution. The non-convex results bound the average of the squared gradient norm over the first steps, or the gradient norm with high probability along the run; they do not say that the iterates converge, which point they approach, or what loss it attains. The convex result bounds the sub-optimality gap at the last iterate and needs a minimizer to exist, since the distance from the initialization to it enters the bound. Nothing on this page is about generalization, and no statement names a network: the theorems are about a differentiable objective that meets a condition, and whether a trained network's objective meets one is the measurement above and not a theorem.

The limits of the condition itself are stated by its sources. The sub-quadratic requirement is proved necessary for gradient descent on a non-convex objective by a construction that makes every step size fail, and is left open for the accelerated method in the convex case. The bound on the Hessian norm holds almost everywhere, and the source proves that it is equivalent to a local Lipschitz condition on the gradient in a ball whose radius shrinks as the gradient grows, which is the form used in the proofs. And the noise conditions differ between the two analyses: the clipped analyses of [[zhang2020why]] assume the gradient error is almost surely bounded, while the stochastic theorem above needs only an unbiased estimate with a bounded second moment, which is what allows gradients that are arbitrarily large with small probability.

> [!notation]
> - $G$ — the bound on the gradient norm along the run: a constant that the theorem bounds the gradient by at every step, in the sense of each statement that embeds this page.
> - $U_{\mathrm{sm}}$ — the effective smoothness bound: the local smoothness $\ell$ of the condition at twice $G$, the constant the run behaves as if it had.

No figure of this wiki plots the curvature of an objective against the norm of its gradient, or the effective smoothness bound of a run against its initial gap, and no experiment of this wiki measures either, so the page shows none.

## Relation to other ideas

The condition is a relaxation of [[Lipschitz gradient of the training objective]], and the page [[Convex optimization basics]] states what the standard condition gives and what it does not say about training a network; the rates that generalized smoothness recovers are the ones stated there. The descent-lemma analysis that these results generalize is the subject of [[Convergence of SGD on nonconvex objectives]], which states the constant-smoothness and bounded-variance assumptions this page relaxes, and of [[Lower bounds for nonconvex optimization]], which is where the question of how many gradient evaluations any first-order method needs sits.

Two directions follow from the condition. The first is the algorithm: [[Gradient clipping]] is the step-size rule whose advantage the linear form was introduced to explain, and [[Convergence of Adam]] and [[Convergence of adaptive methods]] are the guarantees for the adaptive optimizers under the sub-quadratic form, where [[Sub-quadratic smoothness of the objective]] is the condition they assume. The second is the noise: the stochastic theorem above needs only a bounded second moment, while the clipped analyses need an almost sure bound, and [[Heavy-tailed gradient noise]] is the page on the claim that the noise of deep networks has no finite variance at all, a regime in which the bounded-variance theorem does not reach.