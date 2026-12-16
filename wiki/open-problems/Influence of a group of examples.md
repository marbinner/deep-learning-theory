---
type: open-problem
summary: "When can the effect of removing a whole subpopulation be estimated from individual influences, and which interactions account for the error?"
home: "[[Open problems]]"
prerequisites: ["[[Influence functions and data attribution]]"]
status: open
review: draft
---

> [!open]
> When can the change in a scalar measurement after removing a whole group of training examples be estimated from the individual influences of its members, and which properties of the group and of the curvature it induces account for the error?

## The question

![[Effect of removing a group of training examples]]

The definition fixes both the [[Effect of removing a group of training examples|effect of removing the group]] and the additive first-order estimate that sums the influences of its members. No paper examined here states a precise condition or a conjecture for when the two agree. A precise question is therefore to characterize or bound the gap between the removed-group effect and the additive estimate in terms of the members' influences and properties of the group and model.

What a precise statement would need, and no source fixes:

- **The training procedure and reference response.** [[koh2019accuracy]] compares the first-order estimate with the change of an exact minimizer of a regularized convex objective, and [[choi2026groups]] uses the parameter response of the nonlinear proximal Bregman response function (PBRF) as its evaluation reference rather than the response to the reweighted objective. Neither formulation is retraining a nonconvex network from a new initialization, and [[koh2019accuracy]] explicitly asks whether its empirical trends hold for nonconvex models (Section 6).
- **The scalar measurement.** A test prediction, a test loss and the sum of losses on the removed group need not have the same error properties. [[koh2019accuracy]] obtains a cone inequality for the self-loss on the removed group (Proposition 3) but not for an arbitrary test-point prediction (Section 4.4).
- **The group property.** The Newton-influence error of [[koh2019accuracy]] has a term in the removed group's Hessian; [[choi2026groups]] measures dispersion among member-wise responses and its projection onto the target direction. A statement has to say which quantity of the group controls the error and whether it must be measured on the training set, at the fitted parameters, or for the chosen target.
- **The kind of guarantee.** A deterministic bound under stated assumptions, an asymptotic statement about small removal weight, and an empirical rank association are different answers, and a solution has to say which of them it establishes.

## What is known

For [[Fitting linear classifiers for group deletion|regularized logistic and softmax regression]], [[koh2019accuracy]] compares additive group influence with the change after refitting and finds high rank correlation together with individually large errors:

![[Group influence ranks subsets well even when it misestimates the size of their effects]]

Under a convex twice differentiable loss with Lipschitz Hessian, a positive ridge penalty and a measurement function with bounded gradient and third derivative, [[koh2019accuracy]] characterizes the Newton-influence error—the gap between the one-step Newton approximation and the first-order influence—for an exact minimizer. The Newton-influence error splits into a matrix term that measures how much the group's Hessian differs from the full objective's Hessian and a measurement-curvature remainder:

![[The error of a group influence estimate splits into a Newton error and a curvature term]]

When the measurement is the self-loss on the removed group, [[koh2019accuracy]] shows that the first-order influence estimate lies below the one-step Newton approximation and hence below the actual effect, up to a third-order remainder:

![[Influence underestimates the effect of removing a group on its own loss]]

These two results hold under the assumptions of [[Convex twice differentiable loss with Lipschitz Hessian]], [[Measurement function with bounded gradient and third derivative]] and [[Exact minimizer of the training objective]], and they concern a regularized convex objective rather than a nonconvex network. They bound the error through the largest eigenvalue of the full unregularized empirical Hessian relative to the penalty (with the removed group's Hessian entering the matrix term), but they do not give a necessary condition for high correlation, and [[koh2019accuracy]] notes that the theoretical cone in its experiments is large while the observed correlation is better than the cone predicts (Section 4.3).

[[choi2026groups]] start instead from a damped generalized Gauss-Newton matrix and the linearized group PBRF objective. They show that the objective is exactly a Bregman centroid objective whose centroid is the additive group influence estimate built from the member-wise response points:

![[The linearized group influence objective is a Bregman centroid objective]]

The individual response points define a dispersion around that centroid that the additive estimate omits. [[choi2026groups]] defines its target projection as half the variance of the members' unscaled first-order influence scores for a chosen target:

![[Projected Bregman information of a group]]

The Bregman centroid identity is exact for the linearized objective, while the connection between the omitted dispersion and the error of the additive estimate is empirical. In an MNIST multilayer perceptron and a CIFAR-10 ResNet9, [[choi2026groups]] reports a positive rank association between projected Bregman information and the squared error of standard group influence against the nonlinear PBRF change:

![[Projected Bregman information is associated with the squared error of a group influence estimate]]

[[choi2026groups]] shows empirically that partitioning a removal group into two components and optimizing their two coefficients under a quadratic curvature correction improves on scaling the single additive direction:

![[Separately reweighting Bregman components improves the group influence estimate]]

Both empirical results in [[choi2026groups]] also cover a Dogfish logistic regression, whose dataset is not yet a page of the wiki. [[choi2026groups]] reports that the projected Bregman information association weakens as the removal ratio grows (Appendix D.1, Table 5) and that the component-correction accuracy can depend on removal size and component count (Appendix D.1, Tables 6 and 7). It gives no deterministic bound from projected Bregman information to approximation error and states that the association is an empirical question (Sections 3.2 and 6).

## What a solution would have to show

- **A stated reference and a quantitative guarantee.** A theorem or a tested criterion that relates the removed-group effect to individual influences under a named training procedure: an exact minimizer of a stated objective, the nonlinear PBRF response, or retraining a network. It must say how close the additive estimate is to that reference, for which removal weight, and under which assumptions on the loss, curvature and group. The convex propositions of [[koh2019accuracy]] and the linearized identity of [[choi2026groups]] leave the nonconvex retraining case open.
- **An account of group interactions, not only correlation.** The convex analysis uses the Hessian contributed by the group; the Bregman analysis uses dispersion among member-wise responses and its projection onto a target direction. A solution has to show which of these quantities is necessary and which sufficient for the error, and whether a group with large projected dispersion or curvature can still be estimated accurately, or a group with small dispersion can fail. An empirical rank association alone does not settle this.
- **The measurement and the target.** The self-loss cone of [[koh2019accuracy]] does not extend to an arbitrary test prediction, and projected Bregman information depends on the target direction used in its projection. A general answer must distinguish the measurement on which the effect is defined and say how the error depends on it.
- **All removal sizes, including complete deletion.** The linearized Bregman identity is exact at the linearized level, and the empirical association of [[choi2026groups]] is strongest at small removal ratios and weakens as the removed fraction grows (Appendix D.1, Table 5). A solution has to cover the full removal of a group rather than only the derivative at the full training set.
- **An experiment that can be repeated.** On a stated dataset, architecture, training algorithm and group-construction rule, report the actual removed-group effect under retraining, the additive estimate, the proposed interaction statistic, and an out-of-sample check of the resulting bound or correction. The benchmarks measure correlation against their respective references ([[choi2026groups]] also measures raw $R^2$), but neither gives a criterion that predicts success for a new group before measuring its effect.

## Approaches tried

- **Group-deletion benchmarks and convex error analysis** ([[koh2019accuracy]]). The paper constructs groups ranging from $0.25\%$ to $25\%$ of the training set from clusters, random draws and tails of individual influence, then refits regularized logistic and softmax models and measures Spearman correlations of $0.89$ to $0.99$ (Section 3). It also studies predefined groups such as labeling functions and crowdworkers on text datasets (Section 5). Its theoretical part decomposes the Newton-influence error under convexity and Lipschitz Hessian assumptions and the assumption that the measurement function has bounded gradient and third derivative, and derives the self-loss cone (Propositions 2 and 3). It went as far as describing when the first-order estimate underestimates the self-loss and how the cone shrinks with stronger regularization; it stopped at the exact minimizer of a regularized convex objective, and Section 6 leaves the observed high correlation and the behavior of nonconvex networks open.
- **Bregman centroid representation and component correction** ([[choi2026groups]]). The paper represents the linearized group PBRF objective as a centroid objective over member-wise response points, defines projected Bregman information as the omitted dispersion, and uses Bregman clustering to partition a group into components whose contributions sum to the additive estimate (Sections 3 and 4). It then adds a quadratic curvature correction and evaluates it on a Dogfish logistic model, an MNIST multilayer perceptron and a CIFAR-10 ResNet9 against the nonlinear PBRF response (Section 5). It went as far as showing that projected dispersion is positively associated with squared group-influence error and that separately reweighting two components improves median raw $R^2$ and rank correlation over one coefficient; the exact result is only for the linearized objective, the accuracy gains and association are empirical, and the reference is the nonlinear PBRF rather than retraining (Sections 3.2, 6 and Appendix D.1).
- **Survey of group influence** ([[hammoudeh2024training]]). The survey distinguishes group influence as a training subset's total combined influence on a test prediction from pointwise influence and notes that for coherent groups the magnitude of the true influence is generally bounded below by the sum of the magnitudes of the pointwise influences, while existing work on group influence is limited (Section 3.2). It goes as far as collecting definitions and extensions of pointwise methods to groups; it states no bound or criterion for the error of an additive group estimate.
