---
type: concept
summary: "Optimizing through the solution of another optimization problem, as hyperparameter tuning and meta-learning do, and how the outer gradient is computed or approximated."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent]]", "[[Backpropagation]]", "[[Fixed point]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Bilevel optimization minimizes an outer objective evaluated at the solution of an inner optimization problem that depends on the outer variables; the outer gradient — the hypergradient — has no closed form when the inner problem has none, and the wiki holds proved error bounds for the two standard estimators of it, iterative differentiation and approximate implicit differentiation, plus the complexity of the two outer algorithms that use them.

**Bilevel optimization** is the problem of optimizing through the solution of another optimization problem. The inner problem fits model parameters at given values of the outer variables — the hyperparameters or meta-parameters — and the outer objective is evaluated at that fitted solution; hyperparameter optimization and meta-learning are the two instances in machine learning ([[ji2021bilevel]], Section 1; [[grazzi2020iteration]], Section 2). The difficulty is structural: the inner solution is defined only as the solution of the inner problem, so the outer objective is a composition with an implicitly defined map, and its gradient — the [[Hypergradient]] — needs the derivative of that map. The implicit function theorem writes it in closed form when the inner problem is a fixed point, but that form still needs a linear solve in the inner dimension ([[grazzi2020iteration]], equations (4)–(5)). Gradient-based methods therefore estimate the hypergradient, and the wiki's statements collect what is proved about the two standard estimates: iterative differentiation (ITD), which differentiates the inner iterates, and approximate implicit differentiation (AID), which solves the implicit equation approximately; and about the two outer algorithms built on them. The theory is thin relative to the practice — the proved bounds are at fixed outer variables or for idealized algorithms, and the stochastic and non-convex-inner cases are largely open, as the sources' own open directions list them ([[grazzi2020iteration]], Conclusion) — so the page says where each statement stops.

The wiki has no figure of bilevel optimization, so the page shows none.

## Intuition

The setup is the [[Bilevel problem]]: an outer objective $f(\nu) = E(v(\nu), \nu)$ evaluated at the inner solution $v(\nu)$, the inner solution being the unique fixed point $v = \Phi(v, \nu)$ of an update map, or — in the machine-learning form — the minimizer of an inner loss $r(\cdot, \nu)$ ([[grazzi2020iteration]], problems (1)–(2); [[ji2021bilevel]], problem (1), where the inner objective is written `g` and the outer one `\Phi`). Hyperparameter optimization and meta-learning are the two instances the sources name: in hyperparameter optimization the outer variable is a regularization parameter or a kernel width and the outer objective is a validation loss ([[pedregosa2016hyperparameter]], problem (HO)); in meta-learning the outer variable is the parameters of an embedding model shared by all tasks, and the inner loop adapts the task-specific parameters to one task ([[ji2021bilevel]], Section 5).

Two questions follow, and the wiki's statements answer one of them. The first is how to compute the hypergradient at all: the closed form of the implicit function theorem needs a linear solve whose matrix is the Jacobian of the inner update, and the inner problem is only available through its solver. The two answers are ITD — run the inner solver for $t$ steps and differentiate the whole run by the chain rule, as [[maclaurin2015gradient]] do by exactly reversing stochastic gradient descent with momentum, and as ITD-BiO of [[ji2021bilevel]] do — and AID — solve the implicit equation for the hypergradient itself, approximately, as Hoag of [[pedregosa2016hyperparameter]] do. The second question is what an outer algorithm that uses these estimates does, and [[ji2021bilevel]] answer it for the deterministic, nonconvex-outer, strongly-convex-inner case.

The structure of the two answers is visible in the fixed-point form. With the inner problem a contraction, the inner iterates converge geometrically, and differentiating them costs the derivative of a composition of $t$ maps — a product of $t$ Jacobians, computed by the chain rule backwards, exact for the executed run. The implicit equation for the hypergradient, by contrast, is one linear system in the inner dimension, and AID trades the exact solve of that system for an approximate one, paying the error of the solver instead of the cost of the trajectory. The two answers meet at the same object: both estimate $\nabla f(\nu)$, and the difference is in what each spends — memory for the trajectory (ITD) or iterations of a linear solver (AID) ([[grazzi2020iteration]], Section 2.3).

## The smallest model that shows it

The smallest case is the one [[grazzi2020iteration]] build their bounds on. Take the inner problem to minimize a loss $r(\cdot, \nu)$ that is $\mu$-strongly convex and $L$-smooth in the inner variable, and solve it by gradient descent with step $a = 2/(\mu + L)$; the update map $\Phi(v, \nu) = v - a \nabla_1 r(v, \nu)$ is then a contraction with constant $q = (\kappa - 1)/(\kappa + 1)$ in the condition number $\kappa = L/\mu$ (the source's Assumption B, case 1). The inner solution exists and is unique; the inner iterates converge to it at the geometric rate $q^t$.

The hypergradient at a fixed outer variable then has the two estimates, and the source's two theorems bound both. ITD differentiates the $t$ inner steps: the error of its estimate decays like $(c_1 + c_2\, t/q + c_3)\, q^t$ — geometric in $t$ with a prefactor that grows as the contraction constant approaches $1$ ([[The iterative-differentiation hypergradient converges geometrically in the contraction constant]]). AID solves the implicit linear system with any solver of rate $s(k)$: its error is at most a constant times the lower-level solve rate plus a constant times the linear-solver rate, so the error tracks the two solver budgets separately ([[The approximate-implicit-differentiation hypergradient error follows the two solver rates]]). With the same budget on both solvers the AID bound with a fixed-point solve is smaller than the ITD bound, because the geometric sum $\sum_{i=1}^{t} q^i$ is less than $t$ ([[grazzi2020iteration]], Section 2.3).

The outer question is answered by [[ji2021bilevel]] in its own setting, the nonconvex-strongly-convex minimization form with the inner problem solved by plain gradient descent: with the inner objective $\mu$-strongly convex and the outer objective nonconvex, ITD-BiO and AID-BiO reach an [[Epsilon-stationary point]] of the outer objective, AID-BiO better by the orders of $\kappa$ and $\kappa^{0.5}$ in Jacobian- and Hessian-vector complexity ([[ITD-BiO and AID-BiO reach a stationary point of the nonconvex outer objective]]). The error bounds of [[grazzi2020iteration]] above hold in the fixed-point setting with their own assumptions — invertibility of $I - \partial_1 \Phi$ at every inner vector for AID, the contraction for the constants form — and say nothing about an outer algorithm.

## Formal statement

The object itself:

![[Bilevel problem]]

Its gradient, which is the quantity every algorithm estimates:

![[Hypergradient]]

The condition under which the wiki's error bounds hold — the inner update map contracts:

![[The lower-level update map is a contraction]]

The two estimates of the hypergradient, each an error bound at a fixed outer variable:

![[The iterative-differentiation hypergradient converges geometrically in the contraction constant]]

![[The approximate-implicit-differentiation hypergradient error follows the two solver rates]]

And the outer algorithm that puts the estimates to use, with the complexity of each in the condition number of the inner problem:

![[ITD-BiO and AID-BiO reach a stationary point of the nonconvex outer objective]]

## Evidence and limits

The evidence for the estimates is in the sources that prove them, and its shape differs by paper. [[grazzi2020iteration]] prove the two error bounds of the previous section and test them on instances of the fixed-point form: logistic regression with per-feature regularization, kernel ridge regression, biased regularization, hyper-representation, and an equilibrium model in which the contraction is imposed by constraining the spectral norm of the transition matrix; among the three schemes on the hypergradient-approximation experiments conjugate gradients gives the best gradient estimate on average, then the fixed-point method, with iterative differentiation worst (Section 3.1), the AID procedure needs only the last lower-level iterate in memory while ITD needs the whole trajectory (Section 2.2), and where the contraction is not imposed — the spectral norm of the transition matrix left unconstrained — the memory-less AID methods behave unstably while ITD suffers comparatively less (Sections 2.3 and 3). [[ji2021bilevel]] prove the complexities of ITD-BiO and AID-BiO and support the comparison experimentally on few-shot meta-learning (their Figure 2, Section 5); their hyperparameter-optimization experiments (Section 6) run the stochastic stocBiO, not the deterministic pair. [[grazzi2020iteration]] bound the error of each estimate at a fixed outer variable and say nothing about the convergence of an outer algorithm that uses the estimates; [[ji2021bilevel]] analyse the outer algorithm and its guarantee is an $\varepsilon$-accurate stationary point of the nonconvex outer objective, not a global optimum.

The limits are the limits of the settings, and the sources are careful about them.

- The error bounds hold at each outer variable separately, with constants that depend on it through local bounds; the sources state no uniform version over the domain ([[grazzi2020iteration]], Theorems 2.1–2.2 and their proofs), and they say nothing about the convergence of an outer algorithm that uses the estimates — that gap is what [[ji2021bilevel]] fill for their two algorithms.
- The contraction condition is the common assumption of the wiki's three estimates, and it is a real restriction: it holds for gradient descent on a strongly convex smooth inner loss, for accelerated methods in a suitable norm, and for equilibrium models with contractive transitions, but not for an inner problem whose update map is not contractive, and the constant degrades as the inner condition number grows ([[grazzi2020iteration]], Assumption B and its cases; the source's experiments report the memory-less AID methods becoming unstable where the spectral norm is not constrained, while ITD suffers comparatively less, and the conclusion says ITD is the more reliable family when the contraction fails (Sections 3.2 and 4)).
- The warm start that [[ji2021bilevel]] use in both algorithms — each inner loop starts from the previous inner solution, and the conjugate-gradient solve from its previous solution — is what their improved complexities rest on, and [[grazzi2020iteration]] note that a warm start in their setting makes the bounds depend on the upper-level dynamics, which they leave open (Section 2.3).
- The stochastic case is covered by one algorithm only: stocBiO of [[ji2021bilevel]], with gradient complexity $O(\kappa^5 \varepsilon^{-2})$ for the outer objective and $O(\kappa^9 \varepsilon^{-2})$ for the inner one under bounded gradient variance (Theorem 3); the wiki has no statement on the stochastic ITD or on a stochastic estimate with a proved rate under the contraction setting.
- The asymptotic results of [[pedregosa2016hyperparameter]] and the online rule of [[baydin2018online]] are outside the wiki's statements: Hoag converges under summable solver tolerances with no rate (Theorems 1–2, the second as revised in the November 2022 update, which removed an earlier claim of convergence of the iterates), and the convergence theorem of hypergradient descent covers a transitioning, non-stochastic variant in which the step size transitions smoothly to a fixed value (Theorem 5.1); the stochastic online rule used in the experiments of that paper has no proof there.

What this page does not hold is any statement for a non-convex inner problem, any statement about the inner solver's own dynamics over many outer iterations beyond the warm-start analyses above, and any result on the hypergradients of the deep learning models the applications train.

## Relation to other ideas

- The bilevel problem is the formal frame of two pages of this wiki. [[Meta-learning theory]] collects the theory of learning a learner from many tasks, and its meta-objective is a bilevel objective with the adaptation loop as the inner problem; the [[Model-agnostic meta-learning (definition)|MAML]] procedure of [[finn2017model]] is the instance [[ji2021bilevel]] test on. Hyperparameter optimization is the older instance, and [[Learning-rate-free methods]] note in passing that their bound-building alternative avoids methods that use a hyper-gradient to set the step.
- The hypergradient of a [[Deep equilibrium model]] is the same computation with the fixed point in the hidden state instead of the inner solution: [[Gradient of a deep equilibrium model by implicit differentiation]] states it, and the inverse-Jacobian factor $(I - \partial_1 \Phi)^{-1}$ of the [[Hypergradient]] is the same factor there.
- Iterative differentiation is [[Backpropagation]] applied to the training run itself: [[maclaurin2015gradient]] make the run reversible so the reverse pass can recompute the trajectory on the fly, and the memory that ITD costs is the memory that [[Weight decay|the wiki's weight-decay page]] does not discuss but that the reversible method reduces by auxiliary bits.
- The online form of the same idea is the step-size update of [[baydin2018online]]: the learning rate is a hyperparameter differentiated through one inner step rather than through the whole run, updated at every iteration instead of once at the end.
- **What is open.** The wiki has no statement on: a hypergradient estimate under a non-convex inner problem; the benefit of the warm start in the fixed-outer-variable setting ([[grazzi2020iteration]], Section 2.3); a stochastic estimate with a proved rate under the contraction setting; and the interaction of the estimate error with an outer optimizer beyond the two algorithms of [[ji2021bilevel]].

## Research on this topic

No original research on this page yet.