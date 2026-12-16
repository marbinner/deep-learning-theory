---
type: concept
summary: "When every per-example loss vanishes at a common minimizer, the gradient noise of SGD shrinks with the full gradient and a constant step size converges at full-gradient rates."
home: "[[Optimization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> When every per-example loss vanishes at a common minimizer, the gradient noise of SGD shrinks with the full gradient and a constant step size reaches geometric or inverse-step convergence rates.

**Convergence of SGD under interpolation** is the analysis of constant-step-size stochastic gradient descent when the training objective can be driven to zero on every training example. In this regime [[ma2018power]] assumes that the per-example losses vanish at a common minimizer; [[schmidt2013fast]] bounds the largest per-example gradient norm by the full gradient norm ([[schmidt2013fast]], Eq. (5)), from which a bound on the mean square of the error of the stochastic gradient follows ([[schmidt2013fast]], Eq. (10)); and [[vaswani2019fast]] bounds the mean square of the per-example gradient by the full gradient ([[vaswani2019fast]], Eq. (2)) or by the excess objective ([[vaswani2019fast]], Eq. (7)). Under such growth conditions SGD attains convergence rates of the corresponding deterministic gradient method, instead of the slower rates that require a decreasing step size.

## Intuition

The full gradient of the training objective is the average of the per-example gradients. Without a condition on the individual terms, the noise of estimating that average does not shrink with the full gradient, and a fixed step size does not make SGD converge, so a decaying schedule is needed, which is why standard analyses of SGD obtain sublinear rates ([[vaswani2019fast]], Section 1; [[schmidt2013fast]], Section 1).

When the model fits every example, the minimizer of the average is also a minimizer of each per-example loss. Under non-negativity and smoothness, every per-example gradient vanishes at that point as well. The variance of a stochastic gradient can then be controlled by the squared norm of the full gradient, as in the strong growth condition, or by the excess objective, as in the weak growth condition. Both conditions shrink the noise together with the signal, so a constant step size can make geometric progress on strongly convex objectives and inverse-step progress on convex ones ([[ma2018power]]; [[vaswani2019fast]]).

## The smallest model that shows it

Take two training examples and one parameter with a fixed target $\theta^\star$, as in the quadratic least-squares setting that [[ma2018power]] notes satisfies its assumptions (Section 3), and set
$$\ell_1(\theta) = (\theta - \theta^\star)^2, \qquad \ell_2(\theta) = 0, \qquad \mathcal{L}(\theta) = \frac{1}{2}\ell_1(\theta) = \frac{1}{2}(\theta - \theta^\star)^2.$$
Every condition of [[Mini-batch SGD converges exponentially under interpolation]] holds: both per-example losses are non-negative, convex and smooth, $\mathcal{L}$ is $1$-strongly convex and $1$-smooth, and both losses vanish at $\theta^\star$. With batch size $B = 1$, the per-example smoothness bound is $\Lambda = 2$ and the objective bounds are $U = \mu = 1$, so the step size of that theorem is $\eta^\star(1) = 1/2$. A mini-batch of size one draws example $1$ or example $2$ with probability one half each. On example $1$ the update multiplies $\theta_t - \theta^\star$ by $1 - (1/2)\cdot 2 = 0$; on example $2$ the gradient is zero and the iterate does not move. Hence
$$\mathbb{E}\bigl[\mathcal{L}(\theta_t)\bigr] = \frac{1}{2}\left(\frac{1}{2}\right)^t \lVert \theta_0 - \theta^\star \rVert^2,$$
which is exactly the bound of [[Mini-batch SGD converges exponentially under interpolation]], and the example is a special case of the quadratic loss analysed by [[ma2018power]] (Section 4).

## Formal statement

[[ma2018power]] states interpolation directly on the per-example losses, while [[schmidt2013fast]] and [[vaswani2019fast]] work with growth conditions on the gradients. The conditions used below are [[Interpolation of the per-example losses]], [[Non-negative per-example losses]], [[Convex loss in the parameters]], [[Lipschitz gradient of the loss on every example]], [[Lipschitz gradient of the training objective]], [[Strong convexity of the training objective]], [[Convex training objective]], [[Uniform strong growth condition]], [[Strong growth condition]], and [[Weak growth condition]].

![[Mini-batch SGD converges exponentially under interpolation]]

This is the direct interpolation theorem of [[ma2018power]]: a strongly convex smooth empirical objective with convex, smooth, non-negative per-example losses has a geometric rate for mini-batch SGD at a constant step size that depends on the batch size. The paper further analyses the quadratic case and the computational efficiency of different batch sizes ([[ma2018power]], Sections 3 and 4).

![[Strongly convex SGD converges linearly under the strong growth condition]]

![[Convex SGD converges at an inverse-step rate under the strong growth condition]]

The two statements from [[schmidt2013fast]] use the pointwise form of the growth condition and one uniformly drawn example per step. For a strongly convex objective the expected excess objective decreases by a fixed factor; for a convex objective with a minimizer it decreases as $O(1/k)$.

![[SGD reaches a stationary point at an inverse-step rate under the strong growth condition]]

[[vaswani2019fast]] use the mean-square strong growth condition to cover a smooth non-convex objective without curvature assumptions below the smoothness constant. The conclusion is a bound on the smallest expected squared gradient norm along the run, not on the objective value or on convergence to a particular point.

![[A convex interpolating finite sum of smooth losses satisfies the weak growth condition]]

This proposition of [[vaswani2019fast]] is the bridge from interpolation to the weak growth condition. It shows that every convex finite sum of smooth losses that interpolate at a common minimizer satisfies the weak growth condition, with the ratio of the per-example smoothness bound to the objective smoothness bound as the constant.

![[Strongly convex SGD converges linearly under the weak growth condition]]

![[Convex averaged SGD reaches an inverse-step excess loss under the weak growth condition]]

The last two statements of [[vaswani2019fast]] replace the strong growth condition by the weak one. Strong convexity gives a geometric contraction of the expected squared distance to the minimizer, while convexity gives an inverse-step rate for the averaged iterate without strong convexity.

## Evidence and limits

The results are theorems about the optimization conditions they name, not experiments on deep networks. [[schmidt2013fast]] says that the pointwise strong growth condition is very strong and is not satisfied in most applications; [[vaswani2019fast]] introduces the weaker condition as a more practical relaxation (Section 5). [[ma2018power]] assumes that the per-example losses vanish at a common minimizer (Assumption 1), and [[vaswani2019fast]] notes that its strong growth condition forces every per-example gradient to vanish wherever the full gradient does (Section 2), and the same of the weak growth condition (Section 5). Their constant step sizes depend on smoothness constants ([[ma2018power]]; [[schmidt2013fast]]; [[vaswani2019fast]]).

The empirical evidence comes from kernel models on MNIST, HINT-S and TIMIT ([[ma2018power]], Section 5) and from a linear classifier on subsampled data ([[vaswani2019fast]], Section 8). [[ma2018power]] reports training-loss experiments in a kernel learning setting on MNIST, HINT-S and TIMIT, together with tests of the predicted batch-size regimes (Section 5). [[vaswani2019fast]] reports experiments on a synthetic linearly separable data set and on subsamples of CovType and Protein with a linear classifier on RBF features (Section 8). [[schmidt2013fast]] reports no experiments. None of these experiments tests the growth conditions in a deep network.

The guarantees are for the training objective in expectation. [[ma2018power]] states that the rates do not explain why interpolating solutions generalize well; [[vaswani2019fast]] bounds the gradient norm in the non-convex case and the excess objective in the convex cases; and [[schmidt2013fast]] bounds expected excess loss under uniform single-example sampling. None of these results gives a bound on test error by itself.

## Relation to other ideas

This analysis belongs to the optimization side of [[Interpolation]]: the statistical puzzle is why interpolating models generalize, while the question here is why SGD trains them quickly. It also complements the study of [[Critical batch size]], since [[ma2018power]] compares mini-batch sizes, per-iteration contraction, and total gradient computations under interpolation.

[[ma2018power]] states that in the interpolated regime Theorem 1 lets SGD obtain the benefits of variance reduction without modification or extra information, and compares its step size and rate with variance-reduction methods (Section 3.1); [[vaswani2019fast]] notes that variance-reduction methods need additional bookkeeping or a periodic full gradient (Section 1), and [[schmidt2013fast]] notes that the pointwise condition was previously used for incremental gradient methods. The non-convex statement of [[vaswani2019fast]] assumes the strong growth condition (Theorem 3).
