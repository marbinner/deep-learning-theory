---
type: open-problem
summary: "Can a statistic computed before training, from the data distribution and the initialization, predict the order in which a network learns several correlated features?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Can a statistic computed before training — from the data distribution, the target and the initialization — predict the order in which a network learns several correlated features?

## The question

The question asks for a quantity that can be evaluated before any training step and that fixes, or at least predicts, which of several features a network learns first. The features may be correlated with the label and with one another, as in a spurious feature that predicts the label on most examples, or they may be hierarchical components of the same target. The statistic is a function of the data distribution and the initialization rather than of the trajectory: a spectral quantity of a covariance matrix, a correlation coefficient, a magnitude of a coefficient, or a complexity score of a feature are all candidates.

No paper opened for this page states the question in this generality as a precise conjecture. Each source treats a different special case and defines the features and their learning order differently: singular modes of an input-output correlation or cross-covariance matrix in linear networks ([[saxe2013exact]], [[lampinen2019analytic]], [[martin2026silent]], [[corlouer2026stochastic]], [[kunin2025alternating]]), coordinates of a sparse target in a diagonal linear network ([[pesme2023saddle]]), Boolean parity or staircase features in a two-layer ReLU network ([[qiu2024complexity]], [[labonte2026sgd]]), Fourier monomials of hierarchical staircase targets ([[abbe2022merged]], [[abbe2023leap]]), the classes of a softmax classifier ([[tsiolis2026sgd]]), and Hermite polynomials of the principal components of the inputs ([[karkada2026predicting]]). A precise answer therefore has to state which architecture, initialization, objective and algorithm it concerns, how a feature is defined, what event counts as the feature being learned, and which statistic is proposed to predict the order.

## What is known

**Whitened linear networks: order from singular values and initialization.** In a deep linear network with whitened inputs and a training-aligned initialization, the modes of the input-output correlation matrix are learned from the largest singular value downwards because the time to reach half of a mode's final strength falls as its singular value grows.

![[The learning time of a singular mode is inversely proportional to its singular value]]

![[Singular modes of a deep linear network are learned in order of decreasing singular value]]

The exact statements assume that the initialization already has the singular vectors of the data with a decoupled imbalance. For a two-layer linear network from a random isotropic initialization at a vanishing scale, [[martin2026silent]] separates alignment of the singular subspaces from growth of the singular values: at a fixed time the singular subspaces align as the initialization vanishes while the singular values and the loss remain at their initial values, and on the logarithmic timescale in the inverse initialization scale the prediction converges to a truncated singular value decomposition with a threshold moving down the spectrum.

![[Gradient flow from a random isotropic initialization learns a truncated singular value decomposition]]

The rate at which the leading singular subspace aligns is set by the gap between consecutive singular values, so a smaller gap delays alignment.

![[The leading singular subspace aligns at a rate set by the singular-value gap]]

Under stochastic gradient descent on a deep linear network, with whitened Gaussian inputs, balanced weights and modes aligned along training, the source reports that the stagewise dynamics survives and the modes of the teacher are still learned in decreasing order of singular value, with SGD primarily affecting the timescale of each transition (typically slower than gradient descent).

![[Stochastic gradient descent preserves the order in which a deep linear network learns the modes of a teacher]]

**General input covariance and the whitened covariance conjecture.** For a two-layer linear network on Gaussian inputs with a general input covariance, [[kunin2025alternating]] proposes that, in the vanishing-initialization limit, the network learns one rank at a time in the order determined by the eigenvectors of the whitened input-output cross-covariance matrix formed from the input covariance and the input-output cross-covariance. When the input covariance commutes with the product of the cross-covariance matrix with its transpose, it reduces to the previously proposed sequence; when they do not commute, the source proves it only in the commuting case and reports empirical support from Figure 4, leaving the general case open.

![[A two-layer linear network learns one rank at a time ordered by the whitened input-output covariance]]

On binary classification of MNIST digit pairs, [[zhang2026saddle]] measure the durations of the plateaus of a width-1000 two-layer linear network trained from a tiny initialization (batch size 64, learning rate 0.01; the source names no optimizer for the experiment), and find that they approximately match the first singular values of the input-output cross-covariance matrix and of the same matrix with the whitened top direction projected out; $e_1$, the first eigenvector of the whitened matrix $\Sigma_{yx}\Sigma_{xx}^{-1}\Sigma_{yx}^\top$, defines the second of these matrices (Lemma 6 of the source characterizes the fixed points of the linear dynamics by the eigenvectors of that whitened matrix). The source connects this measurement to its own theory, not to any conjecture of [[kunin2025alternating]]; the writer reads it as empirical support for that conjecture in a setting close to it, and the source does not draw this connection. The reading is not a proof: the digits are not a linear teacher with Gaussian inputs, and the match is approximate.

![[A two-layer linear network on MNIST has plateaus whose durations approximately match the singular values of the whitened input-output covariance]]

In [[kunin2025alternating]] the approximation to gradient flow that produces this sequence, Alternating Gradient Flows, is proved to match the sparse saddle-to-saddle sequence for diagonal linear networks (Theorem 3.1) and, for two-layer fully connected linear networks, under the commuting-covariance condition (Appendix D).

![[Alternating gradient flow matches the sparse activation sequence of a diagonal linear network]]

In that diagonal setting, the limiting sequence itself is known exactly: under the restricted isometry property and a gap condition on the target coordinates, the network activates the nonzero coordinates one at a time in decreasing order of magnitude.

![[A diagonal linear network activates the coordinates of a sparse target in decreasing order of magnitude]]

[[martin2026silent]] observes in Section 6 that with a general input covariance the dynamics depends on both the input covariance and the cross-moment matrix, whose singular directions differ in general, and that the learning order may depend on the trajectory itself.

**Correlated Boolean features: initial gradient gaps and their limits.** When a simpler spurious feature is correlated with a more complex core feature on the Boolean hypercube, [[qiu2024complexity]] computes the population gradient gap at initialization for parities in a two-layer ReLU network, assuming all-ones input weights for its informal Lemma 1. The gap on spurious coordinates is larger than that on core coordinates when the correlation is strong and the spurious parity is simpler.

![[The gradient gap at initialization favors a simpler spurious parity]]

The source then reports empirically, on a two-layer network of width 100 trained online by batch SGD with cross-entropy, that simpler spurious features and stronger correlation slow the convergence of the core feature, with a U-shaped dependence on the complexity of the spurious feature and a threshold in the correlation strength.

![[Simpler spurious features and higher correlation slow core feature learning]]

For threshold staircase functions, however, the source reports that the core and spurious features are learned concurrently rather than in separated phases.

![[Core and spurious features are learned concurrently on threshold staircase features]]

A separate exact result for a correlated feature is the XOR task of [[labonte2026sgd]]: with a very strong spurious correlation in the extreme-correlation regime, online minibatch SGD on a two-layer ReLU network drives majority-group accuracy to one and minority-group accuracy to zero, so the spurious feature is the one that is learned. In simulations of the constant-strength case the XOR signal can be learned and the spurious feature is not forgotten.

![[SGD drives the majority group of the XOR task to full accuracy and the minority group to none]]

![[The XOR signal can be learned when the spurious correlation is constant, and the spurious feature is not forgotten]]

**Hierarchical targets: order from the target rather than from input correlations.** For staircase and leap-staircase targets, the order in which coordinates and Fourier monomials are acquired is controlled by the hierarchy of the target. Batch SGD in the mean-field regime learns a sparse Boolean target from $O(d)$ samples only if its Fourier monomials form a merged staircase (Theorem 6 of [[abbe2022merged]] gives the equivalence with the dimension-free dynamics reaching zero risk; Theorem 9 gives the generic almost-sure learnability), and some symmetric merged-staircase targets are not learnable.

![[Batch SGD in the mean-field regime learns exactly the merged-staircase targets]]

Layerwise online SGD aligns the first layer with the support of a leap-staircase target in a number of steps set by the leap complexity, and one gradient step learns a leap-index subspace when the batch reaches the dimension to the leap index.

![[Layerwise online SGD aligns the first layer of a two-layer network with a leap-staircase target's support]]

![[One gradient step learns a leap-index subspace when the batch reaches the dimension to the leap index]]

**Frequencies and variances: a learning time for each feature.** Two results give more than an order. They give the time at which a feature is learned, from a number that is known before training. In a linear softmax classifier with orthonormal class means the number is the frequency of the class, and the result is exact.

![[In softmax regression on orthonormal class means a class is learned after a time inverse to its frequency]]

For a network that learns its features the evidence is experimental. The number is the eigenvalue that a formula gives to a Hermite polynomial of the inputs: a product of input variances, one for each factor of the polynomial, and a coefficient for its degree.

![[The time a network needs to learn one Hermite polynomial follows the inverse square root of its kernel eigenvalue]]

A reduced model with one weight for each input direction gives the same exponent and a constant for each polynomial. Its authors do not claim a proof for networks. They find that it matches the learning times of a wide two-layer network on linear targets and nearly so on quadratic ones.

![[A reduced model of a two-layer network gives the time to learn a Hermite polynomial as an integral over the output weight]]

These results are about features that do not meet. The classes of the first have equations of their own, and in the other two each network learns one polynomial. None of them gives the times when one network learns features that share directions or are correlated. The reduced model also has equations for sums such as one direction plus its product with a second one, and [[turnbull2026feature]] solve them numerically, without a formula for the times. The second formula also needs its exponent explained: it is one half for the networks of the experiment and one for networks close to their linearization, so the statistic does not fix the time without the parametrization.

**An order can depend on the shape of the feature and on the width.** For a target that is a sum of functions of orthogonal directions, the sample size at which a direction can be recovered follows its weight in order of magnitude ([[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it]]). Two directions of similar weight can still appear in the opposite order, because the function along each direction matters too ([[A spectral estimator attains the optimal recovery rate of a scale-free target]]). When the width of a network grows with the input dimension, the order is one of degrees: first the linear part of the target, then the quadratic part, and only then single neurons ([[Before specialization two overlap statistics describe online learning at a width proportional to the input dimension]], [[The specialization time of a network as wide as its input grows as a power set by the first higher Hermite coefficient]]).


## What a solution would have to show

A solution would have to name a statistic of the data distribution, target and initialization that is computable before training, and prove or establish experimentally a rule that relates it to the order in which features are learned. At minimum the rule would specify:

- **The setting and the definition of a feature.** Which architecture, initialization, objective and algorithm are covered, and what counts as a feature and as learning it. The existing results use singular modes, target coordinates, Fourier monomials, and correlated Boolean functions, and their orders are not defined in the same terms.
- **The predicted order and its robustness.** For every pair of features, the statistic should say which is learned first, or give a threshold below which the order can reverse. It should cover the case of more than two features, and say whether the order is strict and whether several features can be learned concurrently, as in the threshold-staircase case of [[qiu2024complexity]].
- **The relation to correlated features.** For features that are correlated with the label and with each other, such as the spurious and core features of [[qiu2024complexity]] and [[labonte2026sgd]], the statistic should account for the correlation strength as well as for the complexity or magnitude of each feature. The initial gradient gap of [[qiu2024complexity]] is only an initial-time quantity and does not by itself cover later phases or concurrent learning. The learning times of [[tsiolis2026sgd]] and [[karkada2026predicting]] cover the whole of training, but for features that are orthogonal or learned in separate runs.
- **The role of the trajectory.** A solution would have to settle whether a single fixed statistic can exist in general. [[martin2026silent]] suggests that with a general input covariance the learning order may depend on the trajectory itself, and in the two-layer linear setting the conjecture of [[kunin2025alternating]] is open when the input covariance does not commute with the product of the cross-covariance matrix with its transpose. Either a statistic is shown to predict the order even there, or a setting is identified in which no such pre-training statistic fixes it.

In the linear settings that are settled, the restrictions are explicit: [[saxe2013exact]] and [[lampinen2019analytic]] assume an initialization aligned with the data's singular vectors; [[martin2026silent]] assumes whitened inputs, two layers and an isotropic imbalance; [[corlouer2026stochastic]] assumes balanced weights and aligned modes for its stochastic differential equations and reports the order as an empirical observation; [[pesme2023saddle]] assumes a design matrix satisfying a restricted isometry property and separated target coordinates; [[kunin2025alternating]] proves its approximation for diagonal linear networks and, for fully connected linear networks, under the commuting-covariance assumption, and leaves its covariance conjecture open in the non-commuting case. [[qiu2024complexity]] evaluates a two-layer network of width 100 trained online by batch SGD with cross-entropy on its Boolean dataset (Section 3); [[labonte2026sgd]] proves its XOR guarantee under an extreme spurious correlation (Theorem 3.2). [[abbe2022merged]] characterize $O(d)$-sample learnability by batch SGD in the mean-field regime through the merged-staircase property, and [[abbe2023leap]] prove their result for a representative subclass of functions on Gaussian isotropic data with two-layer networks and layerwise SGD under additional technical assumptions.

## Approaches tried

**Exact spectral dynamics of linear networks.** [[saxe2013exact]] solves the gradient flow of a deep linear network when the singular modes decouple, and [[lampinen2019analytic]] turns the solution into the sigmoidal wave of learning ordered by singular value. [[martin2026silent]] extends the analysis to random isotropic initialization in the vanishing-scale limit, separating alignment on the timescale set by the singular-value gap from growth on a logarithmic timescale and identifying the truncated SVD threshold. The writer reads these three as yielding a pre-training statistic — the spectrum of a correlation matrix — at the cost of whitened inputs, aligned or isotropic initialization, and linearity; none of them frames its spectrum that way. Their exactness stops at the point where [[martin2026silent]] notes that a general input covariance makes the order potentially trajectory-dependent.

**Greedy low-rank and saddle-to-saddle approximations.** [[kunin2025alternating]] proposes Alternating Gradient Flows as a general approximation to feature learning in two-layer networks, alternating utility maximization over dormant neurons and cost minimization over active ones, and uses it to conjecture a rank-by-rank order for two-layer linear networks with a general Gaussian input covariance. Its proof that the approximation matches gradient flow is for diagonal linear networks and, in fully connected linear networks, for the commuting-covariance case; when the covariance does not commute the conjecture remains open and the support is numerical. [[pesme2023saddle]] gives an exact sparse coordinate order for diagonal linear networks under restricted isometry and a coordinate-gap condition. The source of [[kunin2025alternating]] also states that the correspondence with gradient flow may fail in more general settings.

**Boolean spurious-correlation datasets.** [[qiu2024complexity]] builds Boolean datasets with core and spurious parity or threshold-staircase functions and computes an initialization gradient gap that favours a simpler spurious parity. Its empirical findings show that simpler spurious features and stronger correlation slow core learning, that core and spurious features can be learned concurrently on staircase functions, and that the phases are not generally separated. The source leaves the end-to-end analysis of the Boolean dynamics open (Section 4), and its dataset assumes that the two features depend on disjoint coordinates (Section 5).

**Spurious correlations with exact learning guarantees.** [[labonte2026sgd]] proves for the XOR task on the Boolean hypercube with an extreme spurious correlation that online minibatch SGD drives the majority group to full accuracy and the minority group to none, so the spurious feature is learned. The proof covers a specific spurious correlation and scaling regime, and the constant-strength case is reported as a simulation rather than a theorem (Section 5.1); Remark 3.4 notes that the extreme-correlation condition is needed only for the Phase II analysis, while Phase I holds with constant correlation strength.

**Hierarchical target complexity.** [[abbe2022merged]] characterize the targets learnable from a linear number of samples by batch SGD in the mean-field regime through the merged-staircase property, and [[abbe2023leap]] connect the leap complexity of a staircase target to the number of online-SGD steps needed to align the first layer. The formal results cover staircase and leap-staircase classes on the Boolean hypercube in [[abbe2022merged]] and on isotropic Gaussian inputs in [[abbe2023leap]]. In particular, [[abbe2023leap]] state a general conjecture for uniform Boolean or isotropic Gaussian data and prove a version for a representative subclass of functions on Gaussian isotropic data with two-layer networks under additional technical assumptions on how SGD is run.

**Learning times from the frequency or the variance of a feature.** [[tsiolis2026sgd]] solve softmax regression on orthonormal class means exactly and get the learning time of a class from its frequency alone. [[karkada2026predicting]] measure the time that a wide three-layer network needs for one Hermite polynomial, and plot it against an eigenvalue computed from the covariance of the inputs. The first stops at a linear model whose classes share no features. The second stops at a measurement: a line of slope one half is drawn through the points, no fit is reported, and there is no derivation for networks. [[turnbull2026feature]] derive the exponent and the constants for two-layer networks from a reduced model, by approximations that are not proved, and name a case in which single units go ahead of the model.
