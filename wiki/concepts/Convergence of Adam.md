---
type: concept
summary: "What is proved about the convergence of Adam, the convex problems on which it fails, and the assumptions behind its non-convex guarantees."
home: "[[Optimization]]"
prerequisites: ["[[Adam]]", "[[Adaptive gradient methods]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Adam is proved to approach a critical point of a smooth non-convex objective under assumptions and hyperparameters that its defaults do not meet; on convex problems explicit constructions make it fail, and the repair that restores a proof keeps the per-coordinate learning rate non-increasing.

**Convergence of Adam** is the question of when the [[Adam]] optimizer is guaranteed to approach a solution, and what the guarantees say about the algorithm that training scripts run. [[kingma2015adam]] introduced Adam together with a convergence analysis for online convex optimization. [[reddi2018convergence]] showed that the analysis assumes a property that Adam does not have — that the per-coordinate learning rate never increases — and gave one-dimensional convex problems on which Adam's average regret does not vanish. Their repair, [[AMSGrad]], keeps the per-coordinate learning rate non-increasing and comes with a regret bound. On non-convex objectives, [[defossez2020simple]], [[li2023convergence]] and [[zhang2022adamconverge]] prove that Adam reaches a critical point, or a neighbourhood of one, under different assumptions on smoothness, gradient noise and the decay rates. [[wang2026residence]] prove the matching statements for the closely related [[AdamW]]: that the full state resides near the equilibrium its deterministic dynamics selects, and that on a two-well objective it escapes in exponential mean time. This page sets out the counterexamples, the repair and the non-convex guarantees, and what each of them does and does not say about the Adam that practitioners run. The wider story, including RMSProp and AdaGrad, is on [[Convergence of adaptive methods]].

## Intuition

[[kingma2015adam]] divides the step in each coordinate by the square root of a running average of the squared gradient in that coordinate. When that average is an exponential moving average, a coordinate that has seen a large gradient once keeps a large denominator for a while, but the average forgets: as [[reddi2018convergence]] observes, the influence of a rare large gradient dies out quickly, the denominator falls and the per-coordinate learning rate rises. A learning rate that can rise is one that can run away.

[[reddi2018convergence]] isolate the quantity that measures this: the change from one step to the next of the inverse per-coordinate learning rate. For stochastic gradient descent and AdaGrad that change is positive semidefinite at every step, so the learning rate never increases. For Adam it can be indefinite. The source's counterexample turns this into a failure: a large gradient arrives once every three steps and is scaled down by the second-moment average by a factor of almost its own size, while the two small gradients in between push the iterate in the opposite direction. The iterate settles at the wrong end of the feasible interval and the average regret does not fall to zero.

The repair of [[reddi2018convergence]] is to keep the largest second-moment estimate seen so far, as [[AMSGrad]] does. Then the denominator never decreases, the change of the inverse learning rate is positive semidefinite, and the telescoping argument of the regret proof goes through. The non-convex guarantees of [[defossez2020simple]] and [[li2023convergence]] take a different route. They do not try to keep the learning rate monotone; they assume enough smoothness and enough control of the gradient noise to bound the average squared gradient norm over the run.

## The smallest model that shows it

The smallest setting in which the failure appears, in [[reddi2018convergence]], is one parameter and three linear losses. The feasible set is the interval $[-1, 1]$. At step $t$ the loss is $Cx$ when $t \bmod 3 = 1$ and $-x$ otherwise, with slope $C > 2$; one step in three pulls hard to the left, the other two pull gently to the right, and the best fixed point in hindsight is $-1$. Run Adam with no first-moment memory, a second-moment decay rate tuned to the size of the large gradient, and a step size that decays like the inverse square root of the step. The first step sees the large gradient and moves left; the two gentle steps then move the iterate back, and the second of them returns it to $+1$, where the projection clips it at the boundary. The iterate returns to $+1$ every three steps and stays positive in between, so every block of three steps pays a regret proportional to $C$ against the best fixed point, and the average regret does not fall to zero. This is the construction of [[Adam does not converge on an online convex problem]]. The same paper gives a stochastic version, in which the large-slope loss arrives with a fixed probability chosen with the decay rates and the expected objective has its optimum at the wrong end of the interval; that is [[Adam does not converge on a stochastic convex problem]].

## Formal statement

The failure on convex problems is stated in two notes, one for the online problem and one for the stochastic problem:

![[Adam does not converge on an online convex problem]]

![[Adam does not converge on a stochastic convex problem]]

The repair is [[AMSGrad]], whose per-coordinate learning rate never increases even with a constant second-moment decay rate, and whose regret bound on online convex problems follows the analysis of [[kingma2015adam]] with the flawed assumption replaced:

![[AMSGrad converges on online convex problems]]

On non-convex objectives the first guarantee, from [[defossez2020simple]], assumes a smooth objective that is bounded below, with stochastic gradients that are almost surely bounded in sup norm:

![[Adam and Adagrad converge to a critical point at a rate that decays like the inverse square root of the number of steps up to a logarithm]]

A later analysis, [[li2023convergence]], relaxes both the global smoothness and the boundedness of the gradients: it assumes that the local smoothness grows at most sub-quadratically with the gradient norm, and that the gradient noise is centered and either almost surely bounded or sub-Gaussian:

![[Adam converges to a stationary point of a non-convex objective under relaxed assumptions]]

A third analysis, [[zhang2022adamconverge]], fixes the objective before the hyperparameters, as practice does, and proves convergence of vanilla Adam when the second-moment decay rate is above a threshold that depends on the number of terms:

![[Vanilla Adam converges when the second-moment decay rate is large and the first-moment decay rate stays below its square root]]

The guarantees above are for Adam. [[wang2026residence]] analyse [[AdamW]], Adam with the weight decay decoupled from the gradient step, and say what the run settles at rather than how fast the gradient falls. Conditional on the full state — position and both moment estimates — entering a ball around a locally asymptotically stable equilibrium of the AdamW state field, the state leaves a larger ball over an accumulated-time horizon with probability at most a constant times the horizon times a power of the step size:

![[AdamW with a finite noise moment stays near a stable equilibrium]]

When the step powers are summable and vanish with the step size, the failure probability of convergence is bounded by a constant times that total: unconditionally, to an equilibrium of the selected decay and uniformly in the weight decay under nondegeneracy, or to the selected equilibrium when it is locally asymptotically stable, with a constant that may depend on the decay:

![[Stochastic AdamW converges to the selected equilibrium when its step powers sum to a finite total]]

On a two-well scalar objective the same paper proves that the escape is almost sure at every sufficiently small step size while the mean accumulated time to cross grows exponentially in the inverse step size:

![[The mean time for stochastic AdamW to leave a loss well grows exponentially as the step size falls]]

Two results state the limits of these guarantees. The first is about the default settings: with a constant step size and a fixed second-moment decay rate below one, the bound of [[defossez2020simple]] keeps a positive term that does not vanish, and the source states that Adam with its defaults does not converge:

![[Adam with its default parameters does not converge]]

The second is the divergence side of the large-second-moment-decay result of [[zhang2022adamconverge]]: for any class of finite-sum objectives in the source's growth condition, there is an objective in the class on which Adam diverges when the decay rates lie in an analytic region, and that region grows with the number of terms:

![[Adam diverges on some objectives when the second-moment decay rate is small]]

## Evidence and limits

- The convex counterexamples are worst-case constructions: they exhibit one sequence of losses on which Adam fails, not a claim that Adam fails on typical training runs. [[reddi2018convergence]] says the examples are carefully constructed to demonstrate the problem, and that scenarios in which rare large gradients are followed by small opposite ones can at the very least slow convergence.
- The non-convex bounds are on the squared gradient norm averaged over the iterates — in expectation at a randomly chosen iterate for [[defossez2020simple]], in high probability over the whole run for [[li2023convergence]], and as a minimum over a window of the expected gradient norm for [[zhang2022adamconverge]] — not on the distance to a minimizer and not on the direction in which the iterates settle. A small average says the run visits near [[Critical point|critical points]] on average; it says nothing about which point the run reaches or what loss it attains.
- The assumptions are strong. [[defossez2020simple]] assumes an almost sure uniform sup-norm bound on the stochastic gradients, which the source itself calls a strong assumption. [[li2023convergence]] assumes sub-quadratic smoothness and centered noise that is bounded or sub-Gaussian, and leaves the standard bounded-variance assumption as future work. [[zhang2022adamconverge]] assumes a finite-sum growth condition and a second-moment decay rate above a threshold that depends on the number of terms.
- The hyperparameters in the theorems are far from the defaults. [[defossez2020simple]] reaches its best rate only with a step size that decays like the inverse square root of the number of steps and a second-moment decay rate that grows like one minus the inverse of the number of steps. [[li2023convergence]] needs a step size and a first-moment decay rate of order the square of the target accuracy. [[zhang2022adamconverge]] needs a second-moment decay rate above a threshold that grows with the number of terms. The source of the first result states that Adam with its default parameters does not converge.
- The analyses are of the update rule as the sources state it. Weight decay, warmup and the other additions of a training script are not part of those update rules. The one exception is [[wang2026residence]], whose statements cover [[AdamW]] with a small fixed positive weight decay: where the run settles, and how long residence lasts, under a moment bound on the sampled gradient.
- What the page does not cover is the empirical behaviour of Adam on real training problems, and the implicit bias of adaptive methods, which is a different question from whether the gradient norm falls. Those belong with [[Adaptive gradient methods]] and [[Optimizer-dependent implicit bias]].

## Relation to other ideas

The page sits inside the optimizer half of the [[Optimization]] hub. On the algorithm side it is the convergence story of [[Adaptive gradient methods]]: [[kingma2015adam]]'s Adam is the standard member of a family whose members differ in the averaging function that forms the second-moment estimate, and [[reddi2018convergence]] shows that the convergence of each depends on what that averaging does to the per-coordinate learning rate. On the guarantee side it belongs with [[Gradient descent]] and [[Stochastic gradient descent]]: [[reddi2018convergence]] compares the regret bound of [[AMSGrad]] with the bound of stochastic gradient descent, and [[defossez2020simple]] and [[li2023convergence]] bound the average squared gradient norm, the quantity that the analysis of stochastic gradient descent with momentum in [[defossez2020simple]] also bounds.

The repair — keeping the learning rate non-increasing — is framed by [[reddi2018convergence]] as endowing the algorithm with a long-term memory of past gradients. The source contrasts [[AMSGrad]] with AdaGrad, whose learning rate decreases over time, and observes that a simple average of the past second moments instead of their maximum gives an algorithm similar to AdaGrad, with similar convergence. The open question that remains is the one [[Why adaptive methods beat SGD on transformers]] records: the evidence that Adam trains transformer language models faster than SGD, and the accounts of it. The page states the guarantees and their limits; it does not claim that they explain the practice.
