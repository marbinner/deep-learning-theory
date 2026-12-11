---
type: concept
summary: "When Adam, RMSProp and AdaGrad provably converge, and the counterexamples in which they do not."
home: "[[Optimization]]"
prerequisites: ["[[Adam]]", "[[Stochastic gradient descent (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Adam and RMSProp can fail to converge even on convex problems, because their per-coordinate learning rate can increase over time; AMSGrad repairs this by keeping the learning rate non-increasing, and later analyses prove convergence of Adam on non-convex objectives under sub-quadratic smoothness and bounded gradient noise, with problem-dependent hyperparameters.

**Convergence of adaptive methods** is the question of when the adaptive optimizers of deep learning — [[Adam]], RMSProp and AdaGrad — are guaranteed to reach a solution, and when they are not. The convex setting has explicit counterexamples: [[reddi2018convergence]] exhibit online convex problems on which Adam and RMSProp have non-zero average regret, and show that the proof Kingma and Ba gave for Adam assumed a property — a non-increasing per-coordinate learning rate — that the algorithm does not have. The same paper's fix, AMSGrad, restores the property and comes with a regret bound. On non-convex objectives, where deep learning lives, the story is newer: [[li2023convergence]] prove that Adam reaches a stationary point under sub-quadratic smoothness and bounded gradient noise, without assuming bounded gradients or Lipschitz smoothness, at a rate that does not depend on the dimension. The page sets out the counterexamples, the fix, and the non-convex guarantees, and what each of them does and does not say about the Adam that practitioners run.

## Intuition

An adaptive optimizer scales the step in each coordinate by the running average of the squared gradient in that coordinate. When a coordinate has seen large gradients, its denominator is large and its step is small; when it has seen small gradients, its step is large. This scaling is also where the trouble lies: the denominator is an average that *forgets* — the source's Introduction observes that rare large gradients have their influence die out quickly under the exponential averaging, and proves that limiting the update's reliance to the past few gradients can indeed cause significant convergence issues. If a coordinate sees a large gradient now and small gradients later, its denominator falls, and the next large gradient in that coordinate produces a step larger than the earlier one. A per-coordinate learning rate that can increase is a learning rate that can run away, and the counterexamples of [[reddi2018convergence]] are exactly sequences of losses built so that this happens: rare large gradients in one direction, followed by small opposite gradients that shrink the denominator before the next large gradient arrives.

The property that saves the day is monotonicity. Stochastic gradient descent and AdaGrad have per-coordinate learning rates that never increase — the change of the inverse learning rate stays positive semi-definite at every step, which follows from their update rules. AMSGrad keeps the largest second-moment estimate seen so far, so its learning rate never increases either, and its regret bound follows the same route. The non-convex guarantees of [[li2023convergence]] control the *objective* rather than the learning rate: they assume its curvature grows no faster than sub-quadratically in the gradient norm, and prove that the average squared gradient norm falls below any target.

## The smallest model that shows it

The smallest setting in which the failure appears is one parameter and three losses. Take the feasible set to be the interval $[-1, 1]$ and the loss at step $t$ to be the linear function $Cx$ when $t \bmod 3 = 1$ and $-x$ otherwise, with slope $C > 2$: one step in three pulls hard to the right, the other two pull gently to the left, and the best fixed point in hindsight is $-1$. Run Adam with no first-moment memory, $\beta_1 = 0$, and a second-moment rate $\beta_2 = 1/(1 + C^2)$ tuned to the size of the large gradient. The first step sees the large gradient and moves right; the two gentle steps shrink the denominator, because the average of the squared gradients is dominated by the small gradients most of the time; the next large gradient then arrives with a denominator small enough that the step overshoots back to $+1$. The iterate returns to $+1$ every three steps and stays positive in between, so every block of three steps pays regret at least $2C - 4$ against the best fixed point, and the average regret does not fall to zero. This is the construction of [[Adam does not converge on an online convex problem]]; the paper also gives a similar example in the stochastic setting — the loss at each step is $Cx$ with a fixed probability below one chosen with the decay rates, and $-x$ otherwise, so the expected objective has slope $\delta$ — the stochastic counterexample of [[Adam does not converge on a stochastic convex problem]].

## Formal statement

The counterexample and its generalizations are one phenomenon in several settings — the online problem with the tuned rates, the online problem with any rates satisfying $\beta_1 < \sqrt{\beta_2}$, any positive constant in the denominator, and the stochastic problem — so the page keeps them as two statement notes, the first bundling the three online theorems and the second the stochastic one:

![[Adam does not converge on an online convex problem]]

![[Adam does not converge on a stochastic convex problem]]

The fix is AMSGrad, whose per-coordinate learning rate never increases, even with a constant second-moment rate, and whose regret bound on online convex problems follows:

![[AMSGrad converges on online convex problems]]

On non-convex objectives the guarantee comes from controlling the objective rather than the learning rate:

![[Adam converges to a stationary point of a non-convex objective under relaxed assumptions]]

The conditions these statements rest on are notes of their own: [[Convex loss in the parameters]] for the convex setting, and [[Sub-quadratic smoothness of the objective]] and [[Bounded gradient noise]] for the non-convex one. The sufficient conditions of [[zou2019sufficient]] rest on two further noise conditions, [[The stochastic gradient is unbiased]] and [[The stochastic gradient has bounded second moment]], which this page does not cover.

## Evidence and limits

What is proved is narrow, and the limits matter as much as the theorems.

- The counterexamples are worst-case constructions: they exhibit *one* sequence of losses on which Adam fails, not a claim that Adam fails on typical training runs. The source itself notes that scenarios in which rare large gradients are followed by small opposite ones can at the very least slow convergence, and the failure mode — the iterate settling at the worst point of the feasible set — is extreme.
- The non-convex guarantee of [[Adam converges to a stationary point of a non-convex objective under relaxed assumptions]] bounds the *average* squared gradient norm, not the limit of the iterates: a small average says the run visits near [[Critical point|critical points]] on average, and says nothing about which point the iterates settle at or what loss they reach. The hyperparameters it requires — a step size and a first-moment rate of order the square of the target accuracy — are far smaller than the defaults practitioners use, so the theorem is a guarantee about a different algorithm than the one in most training scripts.
- The noise conditions are strong: [[Bounded gradient noise]] assumes the gradient error is almost surely bounded or sub-Gaussian with a known scale, and the source leaves the standard bounded-variance assumption as future work. Runs whose gradient noise has heavier tails than either condition — the tail-index measurements of [[simsekli2019tail]] find such noise in deep networks — are outside the assumptions of the theorems on this page.
- The guarantees are for the algorithms as specified: AMSGrad's proof needs the first-moment decay rate to decrease over time, although the algorithm is run with it constant in practice, and the non-convex theorems cover the bias correction of Algorithm 1 but say nothing about weight decay or warmup, which real runs add.
- What the page does not cover: the empirical behaviour of Adam on real training problems, the implicit bias of adaptive methods (see [[Optimizer-dependent implicit bias]]), and the sufficient conditions of [[zou2019sufficient]], which give convergence rates under conditions that overlap with but are not the same as the ones above.

## Relation to other ideas

The page sits between two halves of the Optimization hub. On the algorithm side it is the convergence story of [[Adaptive gradient methods]]: Adam, RMSProp and AdaGrad are instances of one generic adaptive framework that differs in the averaging function that forms its second-moment estimate, and the convergence of each follows from what that averaging does to the per-coordinate learning rate. On the guarantee side it belongs with [[Gradient descent]] and [[Stochastic gradient descent]]: the convex regret bounds of AMSGrad are compared in the source with the $O(\sqrt{dT})$ regret of stochastic gradient descent and can be considerably better than it, and the non-convex stationary-point guarantees bound the average squared gradient norm of the iterates.

The repair — keeping the learning rate non-increasing — is framed by the source as endowing the algorithm with a long-term memory of past gradients. The source contrasts AMSGrad with AdaGrad, whose learning rate slightly decreases over time and can decrease significantly, and observes that a simple average of the past second moments instead of their maximum gives an algorithm similar to AdaGrad, with similar convergence. What the page's statements do not cover is the rest of the algorithm practitioners run: [[Adam converges to a stationary point of a non-convex objective under relaxed assumptions]] analyses Adam as in its source's Algorithm 1, with the bias correction, but weight decay and warmup are covered by no statement on this page, and what they do to convergence is open.