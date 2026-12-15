---
type: concept
summary: How stochastic gradient descent on a smooth nonconvex objective reaches a point of small gradient, and the assumptions on smoothness and gradient noise behind the rates.
home: "[[Optimization]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Lipschitz gradient of the training objective]]"]
frameworks: []
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> On a smooth nonconvex objective bounded below, stochastic gradient descent with an unbiased bounded-variance gradient drives the squared gradient to zero in expectation or in a step-size-weighted average at rates set by the number of steps and the noise scale, but the guarantee is about visiting near critical points and not about reaching a global minimum.

**Convergence of SGD on nonconvex objectives** is the question of what a run of [[Stochastic gradient descent|stochastic gradient descent]] guarantees about the gradient of a smooth objective that is not convex. A first-order method cannot be guaranteed to find a global minimizer of an arbitrary nonconvex function, so the results on this page bound the squared gradient along the run and call a small value an approximate [[Critical point|stationary point]]. [[bottou2018optimization]] give the general analysis for constant and diminishing step sizes; [[ghadimi2013stochastic]] introduce the [[Randomized stochastic gradient method]] and prove a finite-time rate, showing that $O(1/\varepsilon^2)$ iterations suffice for the expected squared gradient to reach a target accuracy $\varepsilon$. This page states those guarantees, their assumptions and their limits; which critical point a run visits, and what loss it attains on a deep network, are questions the bounds do not answer.

## Intuition

The engine of the bounds of [[bottou2018optimization]] and [[ghadimi2013stochastic]] is the descent lemma of a smooth objective. Let $\mathcal{L}$ have a gradient that is Lipschitz with constant $U$ ([[Lipschitz gradient of the training objective]]). One step of stochastic gradient descent decreases $\mathcal{L}$ by a term proportional to the step size times the squared gradient, while the inexactness of the stochastic gradient adds a term proportional to the square of the step size times the squared norm of the gradient estimate. When the estimate is unbiased with variance at most $\nu^2$ along the iterates ([[The stochastic gradient is unbiased with bounded variance along the iterates]]), the expected decrease balances a negative term in the squared gradient against a positive term in $\nu^2$. With a small enough step size the negative term dominates on average.

Summing that expected decrease over the steps and using that the objective is bounded below turns the accumulated decrease into a bound on the sum of squared gradients. Two features of the resulting guarantee follow from this picture. First, a constant step size leaves a positive floor proportional to the step size times the noise variance: noise keeps pushing the iterate away from stationary points and stops the average squared gradient from vanishing ([[Constant-step stochastic gradient descent bounds its average squared gradient]]). Second, if the step sizes shrink to zero while their total weight still grows without bound, the noise term becomes summable and the weighted average of the squared gradient vanishes ([[With square-summable step sizes the expected squared gradient of SGD has liminf zero]]). [[bottou2018optimization]] state the constant-step and diminishing-step bounds in this form, and note that with no noise the sum of squared gradients stays finite and the gradient norms tend to zero.

A run does not know the norm of the gradient at its own iterates, so a guarantee on the minimum or on the average needs a way to pick an iterate without inspecting that norm. The bounds of [[bottou2018optimization]] average over all the iterates; [[ghadimi2013stochastic]] instead draw a random output index from the trajectory with probabilities proportional to the step-size weights in the descent lemma, which gives a bound on the expected squared gradient at the returned iterate.

## The smallest model that shows it

To work through the algebra of the bound of [[bottou2018optimization]], take a single parameter $\theta$ and the quadratic objective $\mathcal{L}(\theta) = \tfrac{1}{2} a \theta^2$ with curvature $a > 0$. Its gradient is $a\theta$, so its smoothness constant is $U = a$ and its smallest value is $L_\star = 0$. Suppose the stochastic gradient is unbiased with variance at most $\nu^2$ at every $\theta$, and run stochastic gradient descent from $\theta_0 > 0$ with a constant step size $0 < \eta \le 1/a$.

> [!notation]
> - $a$ — the curvature of the one-parameter quadratic example: the constant of its linear gradient.

Applying the constant-step theorem of [[bottou2018optimization]], [[Constant-step stochastic gradient descent bounds its average squared gradient]], gives for $T$ steps

$$\mathbb{E}\left[ \frac{1}{T} \sum_{t=0}^{T-1} \lVert a \theta_t \rVert^2 \right] \le \eta a \nu^2 + \frac{a \theta_0^2}{T \eta} .$$

The first term is the noise floor: it grows linearly with the step size, and no choice of a constant step size makes it vanish. For $\nu > 0$ and large $T$, choosing $\eta = \theta_0 / (\nu \sqrt{T})$, which lies below $1/a$ once $T \ge (a\theta_0/\nu)^2$, balances the two terms and makes the right-hand side $2 a \theta_0 \nu / \sqrt{T}$. To make the expected average squared gradient at most $\varepsilon$ by this choice needs $T$ of order $\nu^2/\varepsilon^2$, up to the constants $a$ and $\theta_0$, which is the $O(1/\varepsilon^2)$ count of [[ghadimi2013stochastic]], [[Randomized stochastic gradient descent reaches an epsilon-stationary point in order one over epsilon squared iterations]], with the constant $U D^2/N$ term included.

The quadratic is convex, so it shows the algebra of the bound rather than the nonconvex difficulty. [[bottou2018optimization]] note that a nonconvex objective may possess multiple local minima and other stationary points. The example also shows why the noise assumption matters: if the variance $\nu^2$ is large, the constant-step floor $\eta a \nu^2$ is high and the diminishing-step conditions are what let the weighted average fall to zero.

## Formal statement

> [!notation]
> - $N$ — the number of iterations of the method.

The constant-step result of [[bottou2018optimization]] is stated for the general stochastic gradient method under its Assumption 4.3. For the case of an unbiased gradient with bounded variance that the rest of this page uses, it gives the following bound on the average squared gradient over the iterates:

![[Constant-step stochastic gradient descent bounds its average squared gradient]]

With diminishing step sizes that satisfy the classical Robbins–Monro requirements, the same assumptions give the asymptotic statement of [[bottou2018optimization]], their Theorems 4.9 and 4.10:

![[With square-summable step sizes the expected squared gradient of SGD has liminf zero]]

To report a single iterate without knowing the gradient norm, [[ghadimi2013stochastic]] randomize the output index. Their Theorem 1(a) is the following general bound in terms of the step-size sequence and the initial suboptimality gap:

![[The expected squared gradient of randomized stochastic gradient descent is bounded by the initial gap and the gradient noise]]

The constant-step choice of step sizes of [[ghadimi2013stochastic]] gives an explicit rate and the finite-time iteration complexity:

![[Randomized stochastic gradient descent reaches an epsilon-stationary point in order one over epsilon squared iterations]]

## Evidence and limits

The statements on this page are proved in expectation under an objective with a Lipschitz gradient that is bounded below along the iterates. The results of [[ghadimi2013stochastic]] assume the objective is bounded below globally by its smallest value and an unbiased stochastic gradient whose variance is bounded by a constant at every iterate it evaluates (their Assumption A1). The results of [[bottou2018optimization]] are stated under their Assumptions 4.1 and 4.3, and the statements on this page are special cases of Assumption 4.3 for an unbiased gradient with bounded variance; Assumption 4.3 bounds the objective below on an open set containing the iterates and also covers stochastic directions that are biased and have variance that grows with the squared gradient. They require no assumption on data, target, architecture or initialization and hold for every number of steps, because the objective is given directly as a smooth function. In particular, the objective may be nonconvex and need not satisfy the [[Polyak-Lojasiewicz condition]] or strong convexity.

The conclusions are statements about the gradient, not about the distance to a minimizer or the loss. A small average of squared gradients over the first steps says that the run spends much of its time near [[Critical point|critical points]], and a small expected squared gradient at a randomly drawn iterate says that the returned iterate is likely near a critical point; neither says which critical point, whether it is a local minimum or a saddle, or what loss the iterate attains. [[bottou2018optimization]] explain the constant-step floor as the point where noise prevents further progress, and [[ghadimi2013stochastic]] point out that the exact gradient norm cannot be computed cheaply, which is why their method samples an output iterate rather than selecting the best iterate by its exact gradient norm.

The assumptions are strong in ways that matter for deep networks. Smoothness with one global constant $U$, a variance bound that is constant along the iterates, and boundedness below are assumed here; [[bottou2018optimization]] assume boundedness below only over the region the iterates visit, and their Assumption 4.3 also allows biased stochastic directions and variance that grows with the squared gradient, which the statements above do not cover. Noise with infinite variance does not meet the variance condition; the wiki treats the heavy-tailed case in [[Clipped stochastic gradient descent converges under heavy-tailed noise]]. [[ghadimi2013stochastic]] state that the $O(1/\varepsilon^2)$ complexity is attained by the randomized stochastic gradient method on a smooth nonconvex objective and note that the $O(1/N)$ part of their bound is unimprovable for gradient descent methods by the lower bound they cite, while their cited argument does not show it is tight for all first-order methods; the page [[Lower bounds for nonconvex optimization]] collects the general lower-bound question.

The two families of statements bound slightly different objects. The constant-step theorem of [[bottou2018optimization]] bounds the average over the first $T$ iterates and keeps the floor $\eta U \nu^2$; their diminishing-step theorems show that the step-size-weighted average tends to zero and that the expected squared gradient along the run has liminf zero, without an explicit rate in that form. The randomized method of [[ghadimi2013stochastic]] gives the explicit $O(1/N + \nu/\sqrt{N})$ bound for a constant step size, and its two-phase variant evaluates several independent runs to give probability guarantees on the returned point at additional cost; for a constant step size the returned index is uniform over the $N$ iterates, so the bound is on the uniform average of the expected squared gradients over those iterates, while for general step sizes it is the step-size-weighted average.

## Relation to other ideas

The results of [[bottou2018optimization]] and [[ghadimi2013stochastic]] sit beside the surrounding literature. The noiseless limit is [[Gradient descent (definition)|gradient descent]], whose exact worst-case bound on the smallest gradient norm is on [[Gradient descent with a constant step size has an exact worst-case bound on the gradient norm]]. The same descent-lemma analysis under the stronger assumption that the noise vanishes at a minimizer gives the faster rates of [[Convergence of SGD under interpolation]], and the general question of how many gradient evaluations any first-order method needs is on [[Lower bounds for nonconvex optimization]]. For adaptive optimizers the corresponding nonconvex guarantees are on [[Convergence of Adam]] and [[Convergence of adaptive methods]], and for averaging across workers they are on [[Local SGD and federated averaging]].

Two assumptions used by [[bottou2018optimization]] and [[ghadimi2013stochastic]] lead to literatures that relax them. The global Lipschitz gradient is replaced by a local smoothness growing with the gradient norm in [[Generalized smoothness]], and the bounded variance is replaced by a finite lower-order moment in [[Heavy-tailed gradient noise]] and in the clipped method of [[Clipped stochastic gradient descent converges under heavy-tailed noise]]. Why gradient noise is large and heavy-tailed in trained networks is a question of [[SGD noise]], and why a run that does reach small gradient may still end at a poor point is the subject of [[Critical points and saddle points]] and [[Spurious local minima]].
