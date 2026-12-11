---
type: concept
summary: Optimizers that set their own step size from a growing lower bound on the distance from the start to a solution, with proved rates for convex Lipschitz objectives.
home: "[[Optimization]]"
prerequisites: ["[[Adaptive gradient methods]]", "[[Gradient descent]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A first-order method can choose its own step size, with no learning rate to tune and no grid search, by maintaining a lower bound on the unknown distance from its starting point to a solution; for convex Lipschitz objectives this gives the optimal convergence rate asymptotically, and a variant with a better finite-time rate, but the theory does not cover the deep learning problems on which the methods are used.

**Learning-rate-free methods** are optimizers whose step size is computed during the run from quantities the run has already seen, instead of being fixed in advance or found by a grid search. The step size of a subgradient method is proportional to the [[Distance to the solution|distance to the solution]], the distance from the starting point to a minimizer, which is not known before the run: too large a step oscillates around the solution, too small a one makes slow progress. [[defazio2023dadaptation]] introduce [[D-Adaptation]], which keeps a lower bound on that distance and raises it as the run proceeds, and prove that for a convex Lipschitz objective it reaches the optimal rate of the subgradient method without knowing the distance. [[mishchenko2023prodigy]] introduce [[Prodigy]], which also weights the accumulated gradients by the bound, and prove a rate whose dependence on the initial bound is the square root of a logarithm rather than a logarithm. Both papers also give versions built on Adam and SGD, and report that they match hand-tuned learning rates on a range of deep learning problems, with one exception: on vision transformers both trail tuned Adam. Both state that their convergence theory covers only the convex Lipschitz setting.

## Intuition

The step size of a subgradient method is the one place where a run needs to know the scale of its problem. With a step of $D/(G\sqrt{T})$ over $T$ steps, where $G$ bounds the subgradient norms and $D$ is the distance to a solution, the average iterate has a suboptimality of order $DG/\sqrt{T}$, and the source of [[defazio2023dadaptation]] notes that this is worst-case optimal for the class. Adaptivity to $G$ is old: [[AdaGrad (definition)|AdaGrad]] divides by the accumulated squared gradient norms, which are observed as the run proceeds. Adaptivity to $D$ is the other half, and the source frames it as a problem of knowledge: setting the step size optimally requires the distance to a solution, which is not known before the run, and which depends on the starting point as well as on the objective.

D-Adaptation obtains it from an inequality that holds for any run. The weighted sum of the suboptimalities, $\sum_t \delta_t (\mathcal{L}(\theta_t) - \mathcal{L}(\theta^\star))$, is non-negative, because every term is. An upper bound on the same sum, obtained from convexity and the Lipschitz property, contains the unknown $D$ only multiplied by the norm of the accumulated step, so dividing by that norm turns the inequality into a lower bound on $D$ that involves only quantities the run has computed. That is the whole idea: an estimate of the unknown is read off the gap between the two sides of an inequality that must hold. The estimate is then never allowed to fall: the method keeps the largest estimate it has seen so far.

The scheme is conservative in a way that matters for practice. The estimate is a lower bound, so the step it produces is at most the one the true distance would give, and the theorem says that this does not change the rate asymptotically. The source reports that in its example the bound grows toward $D$, and states that it typically does not approach $D$ asymptotically and does not need to (Section 4). What it must not do is exceed $D$, and each estimate is a proved lower bound on $D$, so the largest of them is one too; the running maximum is what keeps the bound from falling. The initial bound is the only input of the method besides the starting point, and the source argues that it is not a hyperparameter: a positive value below the true distance gives the same rate asymptotically, and very small values work because the bound can grow exponentially fast.

## The smallest model that shows it

The smallest case in which the mechanism is visible is one dimension and the absolute value, $\mathcal{L}(\theta) = \lvert \theta \rvert$, which is the example of the source's Figure 1. Start at $\theta_0 = 1$, so the distance to the only minimizer is $D = 1$, and give the method an initial bound $\delta_0 = 0.1$, well below the truth. The subgradient is the sign of the iterate, so every subgradient has norm one and the step-size factor is $\gamma_{t+1} = 1/\sqrt{t+1}$.

The run accumulates the weighted subgradients $s_{t+1} = s_t + \delta_t g_t$ and recomputes the lower bound from them, as the definition of [[D-Adaptation]] sets out. The source's figure plots $\delta_t$ against the step and shows it climbing from $0.1$ toward the true distance, which is what lets the step sizes reach the right scale without any tuning. The figure also shows the iterates that the run visits, starting from $\theta_0$.

The example also shows what the method does not do. The bound is not an estimate that converges to $D$: the source proves that under a mild assumption it is asymptotically at least $D/(1+\sqrt{3})$, not that it tends to $D$, and it reports that the estimate often decreases, and even becomes negative, once the bound is large enough (Section 4). Negative estimates are discarded by the maximum, so a run can finish with a bound a constant factor below the truth and still converge at the right rate.

## Formal statement

The two papers prove their rates for the same setting, a convex objective whose subgradients are bounded, which the wiki records as [[Convex Lipschitz objective]]. D-Adaptation's guarantee is asymptotic and matches the optimal rate of the subgradient method:

![[D-Adaptation attains the optimal rate without knowing the distance to the solution]]

The statement is asymptotic because for a fixed number of steps a worst-case objective can make the bound depend on the initial bound; the source also proves a non-asymptotic version whose bound is worse only by a factor logarithmic in the ratio of the distance to the initial bound (Theorem 2). The rate itself does not depend on the initial bound, which is what it means for the method to be free of a learning rate.

Prodigy changes where the bound enters. Instead of dividing the accumulated gradients by the unweighted sum of their squared norms, it weights each gradient by the bound that was current when it was seen, which makes the step size provably larger while keeping the error term under control. Its dual-averaging version reaches the following rate:

![[Prodigy attains the coin-betting rate without knowing the distance to the solution]]

The bound holds once the number of steps is at least of the order of a logarithm of the ratio of the distance to the initial bound, and its dependence on the initial bound is the square root of a logarithm, the same dependence that coin-betting methods have and better than the logarithm of the earlier D-Adaptation bound. The price is a logarithmic factor in the number of steps for the gradient-descent version, which the dual-averaging version does not have; the source notes that this difference is mostly theoretical, because gradient descent performs better in practice (Section 2).

## Evidence and limits

The gap between what is proved and what is used is the main thing to keep in view.

- Both rate theorems are for a convex, Lipschitz objective, evaluated deterministically. The versions that the papers run on networks replace the exact subgradient by a stochastic one and add momentum and coordinate-wise scaling, and the theory of both is stated for the deterministic objective: the source of [[D-Adaptation attains the optimal rate without knowing the distance to the solution]] calls its analysis a "very restricted problem setting" (Section 4.2), and the source of [[Prodigy attains the coin-betting rate without knowing the distance to the solution]] runs its convex experiments in full batch because that "matches the assumptions of our theory" (Section 6).
- The experiments are broad but report final metrics rather than the constant in the rate. [[defazio2023dadaptation]] report that D-Adaptation matches a grid-searched learning rate on twelve convex logistic-regression problems and matches or comes close to the hand-tuned baseline on image classification, machine translation, masked and autoregressive language modelling, object detection, MRI reconstruction and recommendation, with one negative result: on vision transformers it underperforms the hand-tuned baseline, which the paper suggests may be explained by the sensitivity of that problem to the initial learning rate (Section 7.7). [[mishchenko2023prodigy]] report that Prodigy closes most of that gap, reaching a test accuracy of 74.63 per cent against 75.4 per cent for tuned Adam on the vision transformer, and that on the other large-scale problems it matches the baselines, converging faster in training loss on the smallest one (Section 6.1).
- The initial bound is argued away rather than proved away. The source of D-Adaptation reports that on the twelve convex problems the final accuracy does not depend on the initial bound over a range from $10^{-16}$ to $10^{-2}$, and concludes that it is not a hyperparameter (Section 7.10). That is an observation on those problems, not a theorem about all of them; the theorem needs the initial bound to be below the true distance, which is not known before the run.
- What the methods do not remove is the schedule. D-Adaptation accepts an optional schedule that multiplies its computed step, and the source recommends using the schedule one would use without it, with the computed step as the base value (Section 6). A method that needs a warmup and a decay is free of a base learning rate, not of every choice about the step.

The lower complexity bound says where the remaining gap is, and it is a result of its own:

![[No exponentially bounded method beats the Prodigy rate]]

The source notes that its construction only covers a number of steps small relative to the ratio of the distance to the initial bound, and that a more general lower bound is open (Section 3).

## Relation to other ideas

The page sits beside [[Adaptive gradient methods]], and the two adapt to different unknowns. AdaGrad, RMSProp and Adam adapt to the scale of the gradients, coordinate by coordinate, and the source of D-Adaptation describes its method as the AdaGrad step size with the distance supplied by a lower bound. Learning-rate-free methods adapt to the distance, and the two kinds compose: the papers' SGD and Adam variants are exactly that composition, and the Adam version of [[Prodigy]] is the one used in every deep learning experiment of that paper.

Three older ways of removing the learning rate are the reference points: the Polyak step size and coin betting in both papers, and exact line searches in the source of D-Adaptation. The Polyak step size replaces the distance by the suboptimality $\mathcal{L}(\theta_t) - \mathcal{L}(\theta^\star)$, and so needs the optimal value instead; the source of D-Adaptation notes that estimates of it tend to give unstable convergence, and that a restarting scheme recovers the optimal rate up to a logarithmic factor. Exact line searches give the optimal rate with no problem constants, but the source describes relaxing them to approximate searches as non-trivial without smoothness. Coin betting, and its practical variant COCOB, works in the online setting and gives a rate with a square root of a logarithm in the distance, which Prodigy matches; the source of D-Adaptation reports that COCOB could not match the tuned baselines on any of its deep learning problems, and attributes much of the gap to its inability to use a schedule (Section 7.12).

The closest relative in the same setting is the DoG method, which estimates the distance by the largest distance from the start seen so far; the source of [[defazio2023dadaptation]] describes it as concurrent work, and both papers note that this estimator is not bounded in general and that DoG needs additional damping to converge, and compare their rates with its logarithmic dependence on the initial bound. The relation to [[Learning rate schedules and warmup]] is complementary rather than competing: the computed step is a base value on which a schedule can still act, and the source of D-Adaptation describes building the bound during warmup as one advantage over methods that use a hyper-gradient to decide only whether the step is too large or too small (Section 4.1).
