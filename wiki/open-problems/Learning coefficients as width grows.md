---
type: open-problem
summary: "How quickly can width grow with sample size while a fixed-architecture singular learning coefficient still predicts the Bayesian generalization error?"
home: "[[Open problems]]"
prerequisites: ["[[Singular learning theory]]"]
status: open
review: draft
---

> [!open]
> For a model whose width $m$ grows with the sample size $n$, how fast may $m$ grow while the Bayesian generalization error is still given to leading order by $\Lambda_m / n$, the singular learning coefficient of the architecture at width $m$ divided by $n$?

## The question

Let an architecture be indexed by its width $m$, with parameters in $\mathbb{R}^{p(m)}$, a fixed truth and prior, and a learning coefficient $\Lambda_m$. For each fixed $m$, take the sample size $n \to \infty$. The question asks for which sequences $m(n) \to \infty$ the Bayesian predictive distribution $\hat q_{n,m}$ of the model of width $m(n)$ still obeys

$$\mathbb{E}\bigl[G(\hat q_{n,m})\bigr] = \frac{\Lambda_{m(n)}}{n} + o\!\left(\frac{1}{n}\right),$$

with a remainder that is uniform along the sequence of architectures, and for which rates the leading term $\Lambda_{m(n)}/n$ or the expansion itself fails. The coefficient is the one computed with the architecture held fixed at each width, not a coefficient of a limiting model.

No paper cited here states this question as a conjecture, and the page states no conjecture of its own. What is missing for a precise statement is the following: whether the comparison coefficient is $\Lambda_{m(n)}$ of the model at each width or a limit $\Lambda_\infty$ of the coefficients; which sizes besides the hidden width are allowed to grow with $n$ (depth, input and output dimension, the number of layers); in what metric the generalization error is measured; and what uniformity is required of the $o(1/n)$ remainder and of the constants that enter the fixed-width proof. Without these choices a rate cannot be stated as true or false.

> [!notation]
> - $\Lambda_m$ — the [[Learning coefficient (definition)|learning coefficient]] of the model of width $m$, at the fixed truth, prior and data distribution.
> - $\hat q_{n,m}$ — the [[Bayes predictive distribution]] of the model of width $m$ after $n$ training examples.
> - $G$ — the [[Generalization error of a predictor (definition)|generalization error]] of a predictor.

## What is known

For a fixed finite-dimensional model whose truth is realizable, whose negative log likelihood is analytic and whose log density ratio has relatively finite variance, the average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size:

![[The average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size]]

The same coefficient governs the Bayesian free energy, whose expansion replaces half the parameter count by the learning coefficient:

![[The Bayesian free energy expands with the learning coefficient in place of half the parameter count]]

Both results are stated for a fixed finite-dimensional model. The second also records how the regular-model value $p/2$ is replaced in singular models: the learning coefficient equals $p/2$ in a regular model whose prior is positive at a true parameter, is strictly below $p/2$ when the Hessian of the loss vanishes at a true parameter at which the prior is positive ([[watanabe2022recent]], Section 3), and is at most $p/2$ for a strictly singular realizable model ([[murfet2023deep]], Section 3). Neither statement covers a width or depth that grows with $n$, or how the coefficient depends on width; the width dependence below is shown by the exact deep-linear formulas.

For deep linear networks the width dependence of the coefficient at fixed finite widths is known exactly. With Gaussian noise and a realizable linear truth, the coefficient is an explicit function of the layer widths and the rank of the true product:

![[The learning coefficient of a deep linear network is determined by its layer widths and the rank of the true map]]

The geometric account identifies it with half the codimension of the set of weight tuples whose product is the true matrix:

![[The learning coefficient of a deep linear network is half the codimension of the fiber of its product map]]

The one-output rank-one case of Aoyagi's formula has one layer of width equal to the rank and gives $\Lambda_m = (d+1)/2$, independent of the hidden widths and depth. In general the explicit formula depends on the output and input widths together with the subset of layers whose widths minus the rank are smallest, so layers outside that subset can drop out of the coefficient. In the zero-target example of Pepin Lehalleur and Rimányi with all layer widths equal to $d$, the codimension grows quadratically in $d$ at fixed depth.

Two other limits describe what happens when width is not fixed. At the opposite end, with the sample fixed and the width growing without bound in the standard fixed-sample infinite-width limit, the posterior over the random kernel forgets the data and obeys the prior's large-deviation principle:

![[At infinite width the posterior measure over the kernel obeys the prior's large-deviation principle]]

That result is a limit at fixed sample size as width tends to infinity. The fixed-width theorem above is the other limit: $n \to \infty$ with the model dimension held fixed. When the width grows in proportion to the sample size, and the input dimension grows with them, the Bayesian posterior kernel of a deep linear network instead retains a target-dependent correction of order one over the width:

![[The posterior kernel in the proportional limit carries a term proportional to the target Gram matrix]]

That limit takes the width, input dimension and sample size to infinity with the sample-to-width and sample-to-input-dimension ratios fixed, and yields a limit governed by those ratios and the temperature.

## What a solution would have to show

The expansion in the question above is the statement to be proved or refuted for a sequence $m(n) \to \infty$, with the remainder uniform along the sequence.

The results above are stated in separate regimes. The fixed-width theorems hold for a fixed finite-dimensional model as $n \to \infty$ ([[watanabe2022recent]], [[murfet2023deep]]), and the deep linear formulas hold at fixed finite layer widths ([[aoyagi2025singular]], [[pepinlehalleur2024geometry]]). The infinite-width posterior statement is a limit at fixed sample size as width tends to infinity ([[bassetti2025feature]]), and the proportional statement takes width, input dimension and sample size to infinity at fixed ratios ([[li2021statistical]]). In a regular model whose prior is positive at a true parameter, the learning coefficient is $p/2$ ([[watanabe2022recent]], Section 3); in singular deep linear networks the exact formulas above show that $\Lambda_m$ can be independent of the hidden widths or can grow quadratically with them. Among the papers cited here, the width dependence of the coefficient for nonlinear networks is computed only for three-layer ReLU networks with a fixed finite architecture ([[aoyagi2025singular]], Theorem 6).

## Approaches tried

**Fixed-architecture singular learning theory.** The standard results of [[watanabe2022recent]] and [[murfet2023deep]] establish the free-energy and generalization-error expansions for a fixed finite-dimensional realizable model, and the learning coefficient is an invariant of the model, truth and prior. The formulas they prove are embedded above as [[The Bayesian free energy expands with the learning coefficient in place of half the parameter count]] and [[The average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size]].

**Exact width dependence for deep linear networks.** [[aoyagi2025singular]] computes the learning coefficient and its order for multilayered linear networks with thresholds and Gaussian noise, and for three-layer ReLU networks, in terms of the layer widths and the rank of the true product. [[pepinlehalleur2024geometry]] gives a geometric formula for the same threshold as half the codimension of the fiber of the multiplication map, proves its permutation invariance in the layer widths and derives an explicit formula for that codimension. Both give exact values at fixed finite layer widths; the geometric result is global while the local value at every optimum is stated as expected, not proved ([[pepinlehalleur2024geometry]], Remark 8.7).

**Infinite-width Bayesian limits at fixed sample.** [[bassetti2025feature]] represents the prior and posterior predictive of finite-width Bayesian deep linear networks exactly as mixtures of Gaussians, and proves that in the standard fixed-sample infinite-width limit the posterior measure over the kernel satisfies a large-deviation principle whose rate function does not depend on the data, recovering the Gaussian process posterior. In the mean-field feature-learning infinite-width limit of its Proposition 10 the rate function depends explicitly on the training inputs and labels, so data-dependent feature learning does not disappear at infinite width in that regime. The standard statement is embedded above as [[At infinite width the posterior measure over the kernel obeys the prior's large-deviation principle]].

**Proportional Bayesian limits.** [[li2021statistical]] takes the thermodynamic limit in which the width, input dimension and sample size all grow together with the sample-to-width and sample-to-input-dimension ratios fixed, integrates the weights layer by layer, and obtains an order parameter that renormalizes the kernel. The posterior kernel equals the Gaussian process kernel to leading order and carries a target-dependent correction of order one over the width, whose relative strength compared with the Gaussian process term grows with depth in the regime where the weight noise parameter is small; the phase diagram of the generalization error in the source is drawn in the plane of the weight noise parameter squared and the input-layer mean squared readout. The approach is the source's exact mean-field calculation in the thermodynamic limit for deep linear networks. The statement is embedded above as [[The posterior kernel in the proportional limit carries a term proportional to the target Gram matrix]].

**Fixed-width numerical calibration.** The local learning coefficient estimator has been checked against the known theoretical coefficient of deep linear networks at fixed large widths and fixed sample sizes ([[The local learning coefficient estimator recovers the theoretical coefficient of deep linear networks]]).
