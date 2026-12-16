---
type: open-problem
summary: "Which properties of the class distributions determine how much clean accuracy an optimal classifier must sacrifice for a specified perturbation radius?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Given a balanced binary classification task on a metric space and a perturbation radius $\varepsilon$, which geometric properties of the two class-conditional distributions determine the optimal robust classification error, and the best standard accuracy achievable at a specified robust accuracy?

> [!notation]
> - $p_0$ — the class-conditional distribution of the inputs carrying the negative label.
> - $p_1$ — the class-conditional distribution of the inputs carrying the positive label.
> - $\rho$ — the distance of the metric space on which the inputs and the perturbation neighborhoods are defined.
> - $\varepsilon$ — the radius of the perturbation ball: the largest change the adversary may make to an input.
> - $\beta$ — the robust classification error of a classifier.
> - $\beta_{\mathrm{std}}$ — the standard classification error of a classifier.
> - $N$ — a neighborhood map: $N(x)$ is the closed set of inputs that the adversary may move $x$ to.
> - $T_N$ — the adversarial transport cost between the two class-conditional distributions.
> - $D_\varepsilon$ — the transport cost of Pydi and Jog between the two class-conditional distributions: the least probability that two coupled inputs are at distance more than $2\varepsilon$.

## The question

A classifier on a balanced binary task may be accurate without an adversary and wrong inside the perturbation ball of many inputs, or it may give up some clean accuracy to move its decision boundary away from the data. The question this page asks is what, in the two class-conditional distributions $p_0$ and $p_1$ and in the geometry of the perturbation sets, fixes that exchange: which properties determine the least robust classification error $\beta$, and the best standard error $\beta_{\mathrm{std}}$ that a classifier can have while its robust error is at most a specified value. The property of a task that admits no classifier both accurate and robust is [[Trade-off between standard and robust accuracy]].

No paper on this page states this question as a conjecture, and the wiki holds no open conjecture that states it. A precise statement of the question would specify which geometric quantities determine the answer. The transport cost $T_N$ of [[bhagoji2019lower]] already enters an exact characterization of the optimal robust error over all measurable classifiers on a balanced binary task ([[The optimal robust error of a balanced binary task is half one minus its adversarial transport cost]]), but it is defined by an infimum over couplings of $p_0$ and $p_1$; it is not by itself a formula in more basic properties such as a Wasserstein distance, a concentration modulus, a dimension or a curvature. Whether any such finite list of quantities determines $T_N$, or the whole frontier of pairs $(\beta_{\mathrm{std}},\beta)$, is a question this page raises; the sources on this page do not state it. [[dohmatob2019generalized]] suggests in its concluding remarks that a modulus of concentration of the class-conditional distributions might completely characterize adversarial robust accuracy, but it states this as a direction for future work rather than as a precise conjecture, and it does not state the trade-off frontier as a conjecture.

## What is known

The known results collected here are population statements about classifiers, obtained through a boundary decomposition, optimal transport, the shared-covariance Gaussian model, and a concentration condition.

### Boundary error and surrogate bounds

The first line of results decomposes the robust error of a score function into its standard error and the mass of correctly classified inputs that lie within the perturbation radius of the decision boundary ([[zhang2019theoretically]]). A task on the unit interval whose labels alternate at the scale of the perturbation radius shows that the two terms can point in opposite directions, and the decomposition turns the trade-off into a bound through a classification-calibrated surrogate loss.

![[Robust error splits into standard error and boundary error]]

![[A label pattern at the perturbation scale has standard error zero and robust error one]]

![[The excess robust error is bounded by a calibrated surrogate loss and boundary mass]]

The decomposition holds for every distribution and every measurable score function; the theorem bounds the robust error through the excess surrogate risk and the boundary mass, and the source uses the bound to motivate TRADES (Section 4).

### Transport characterizations

The second line expresses the optimum through a cost between the two class-conditional distributions. In [[bhagoji2019lower]] the cost charges one when the perturbation neighborhoods of two coupled inputs are disjoint, and for balanced binary tasks its infimum over couplings enters the exact characterization of the least robust classification error over all measurable classifiers. [[pydi2020adversarial]] uses the cost $D_\varepsilon$ that charges one when two coupled inputs are more than $2\varepsilon$ apart, and proves the corresponding characterization for classifiers that are indicators of topologically closed sets; Section 3.1 compares this setup with the measurable-set formulation of [[bhagoji2019lower]].

![[The optimal robust error of a balanced binary task is half one minus its adversarial transport cost]]

Two inequalities read the optimal adversarial risk through Wasserstein distances, one giving a lower bound in terms of a Wasserstein distance of finite order and the other giving an exact threshold in the infinity-Wasserstein distance ([[pydi2020adversarial]]).

![[The optimal adversarial risk is bounded below by a Wasserstein distance between the class conditionals]]

![[The optimal robust error is one half exactly when the infinity-Wasserstein distance is at most twice the radius]]

The transport identity holds for any upper-hemicontinuous neighborhood map between Polish spaces with nonempty closed values and reduces the classifier problem to the geometry of the two class conditionals. The source states its two Wasserstein inequalities for classifiers that are indicators of topologically closed sets, and compares that setup with measurable sets in Section 3.1; it says that these Wasserstein bounds are often too loose to use in practice, which motivates computing the transport cost directly (Section 4).

### The shared-covariance Gaussian model

When the two class conditionals are Gaussians with opposite means and a common covariance, the transport problem has a solution through a finite-dimensional convex program ([[bhagoji2019lower]]). The optimal value of that program sets the optimal robust error, and linear classifiers attain it.

![[In the shared-covariance Gaussian model the optimal robust error is set by a convex program]]

The same model shows how the relation between the geometry of the data and the geometry of the adversary affects the optimal classifier and can erase useful features ([[bhagoji2019lower]]).

![[A mismatch between data and adversary geometry makes the optimal Gaussian classifier depend on the budget]]

It assumes a shared covariance and Gaussian class conditionals; the source leaves non-Gaussian class conditionals and multiclass classification for future work.

### Concentration inequalities and dimension

A third route assumes that each class-conditional distribution satisfies a quadratic transport inequality, so that its blowups around any set concentrate at a Gaussian rate ([[dohmatob2019generalized]]). The bound applies class by class and decays after a critical radius determined by the concentration scale and the classifier's clean error on that class.

![[Under a quadratic transport inequality the robust accuracy of a class decays after a critical radius]]

On flat Euclidean space the critical radius is rescaled by a power of the input dimension, and the rescaling is strongest in the infinity norm ([[dohmatob2019generalized]]).

![[In flat Euclidean space the critical radius shrinks with the dimension in the infinity norm]]

The inequality is satisfied by log-concave distributions on manifolds with a curvature lower bound, by elliptical Gaussians and by the volume measure on compact manifolds of positive Ricci curvature; the theorem assumes the classifier is not perfect on the class, since for a perfect classifier the factor defining the critical radius is infinite (Section 2.4).

### An explicit trade-off from feature geometry

A separate model builds the trade-off into the distribution: one feature is moderately correlated with the label and many features are only weakly correlated with it, and an adversary can reverse the weakly correlated features when the perturbation radius is at least twice their mean ([[tsipras2019robustness]]).

![[Any classifier with high standard accuracy has low robust accuracy on the model with weakly correlated features]]

The theorem gives a relation between standard accuracy and robust accuracy for every classifier on that task. The source states that the trade-off is an inherent trait of the data distribution itself and not due to having insufficient samples (Section 2.1).

## What a solution would have to show

This page raises the following questions, which the sources on this page do not state as such. For a class of balanced binary tasks on a metric space with a perturbation neighborhood, a solution would state which geometric properties of $p_0$ and $p_1$ determine the optimal robust error and the attainable frontier of pairs $(\beta_{\mathrm{std}},\beta)$ over measurable classifiers. The transport identity of [[The optimal robust error of a balanced binary task is half one minus its adversarial transport cost]] gives the optimal robust error in terms of the transport cost $T_N$ over all measurable classifiers. This page asks whether quantities computable from the class-conditional geometry can further express $T_N$, or the whole frontier, in the way the Gaussian convex program of [[In the shared-covariance Gaussian model the optimal robust error is set by a convex program]] computes the optimal robust error in the shared-covariance case. This page further asks whether those quantities scale with the dimension and the perturbation norm, in the way [[In flat Euclidean space the critical radius shrinks with the dimension in the infinity norm]] scales the concentration critical radius, and whether they distinguish the cases where the optimal robust error is below its largest value from those at the threshold of [[The optimal robust error is one half exactly when the infinity-Wasserstein distance is at most twice the radius]].

A solution to the trade-off question would have to say more than the optimal robust error. The transport identity of [[The optimal robust error of a balanced binary task is half one minus its adversarial transport cost]] concerns the optimal robust error alone; as this page reads the source, it does not state the standard error of the classifiers that attain the optimum. The trade-off statement of [[Any classifier with high standard accuracy has low robust accuracy on the model with weakly correlated features]] bounds the robust accuracy of every classifier in terms of its standard accuracy on one distribution. This page asks, as a question not stated in the sources, what standard error is attainable at each robust error, that is, what the frontier of pairs $(\beta_{\mathrm{std}},\beta)$ is, and whether that frontier is fixed by the same geometric quantities that fix the optimal robust error; the Gaussian solution of [[In the shared-covariance Gaussian model the optimal robust error is set by a convex program]] gives the optimal robust error but, as this page reads it, does not state the whole frontier.

The known results also leave out the setting in which robustness is learned. The transport identities optimize over all measurable classifiers, so for a restricted hypothesis class the transport cost is only a lower bound on the adversarial error ([[bhagoji2019lower]]); the surrogate bound of [[The excess robust error is bounded by a calibrated surrogate loss and boundary mass]] is a population statement about measurable score functions, and its source leaves finite-sample generalization for future work. This page raises the further question how much of the observed accuracy-robustness trade-off is fixed by the class-conditional geometry and how much comes from the hypothesis class, the finite sample, or the training algorithm; the sources do not state this decomposition.

Finally, the sources state their results for several settings: binary classification with $0$-$1$ loss ([[zhang2019theoretically]] assumes no balanced priors, while [[bhagoji2019lower]] and [[pydi2020adversarial]] assume equal class priors), shared-covariance Gaussians with specific perturbation sets, multiclass classification under a quadratic transport inequality ([[dohmatob2019generalized]]), and the explicit feature model ([[tsipras2019robustness]]). The sources themselves name multiclass classification, non-Gaussian class conditionals, more general couplings and more general threat models as open directions ([[bhagoji2019lower]], [[pydi2020adversarial]], [[dohmatob2019generalized]]). This page raises the further question whether the transport cost remains the right object outside the binary setting, and which concentration or curvature conditions replace the quadratic transport inequality for distributions that do not satisfy it; the sources do not state either question in this form.

## Approaches tried

**Boundary error and calibrated surrogate losses** ([[zhang2019theoretically]]). The paper decomposes the robust error of any measurable score function into its natural error and a boundary error, gives a toy distribution on the unit interval on which the Bayes classifier and the constant classifier trade clean and robust error ([[A label pattern at the perturbation scale has standard error zero and robust error one]]), and proves a tight bound on the excess robust error through the excess risk of a classification-calibrated surrogate loss and the boundary mass ([[The excess robust error is bounded by a calibrated surrogate loss and boundary mass]]). The same bound motivates TRADES, which minimizes a surrogate loss together with a worst-case surrogate penalty between the scores of an input and its perturbed copy. The analysis is at population level for arbitrary measurable score functions and a chosen loss; the authors leave finite-sample analysis to future work, the toy example is constructed to exhibit a trade-off, and the experiments train convolutional and residual networks on MNIST, CIFAR-10 and Tiny ImageNet; robust test accuracy is estimated with projected gradient descent attacks on MNIST and CIFAR-10, and with black-box untargeted attacks from the top-5 competition submissions on Tiny ImageNet (Section 5). The approach explains how a surrogate objective balances the two errors.

**Optimal transport and Gaussian convex programs** ([[bhagoji2019lower]]). The paper defines an adversarial cost that is one when two perturbation neighborhoods are disjoint and proves an exact transport characterization of the optimal adversarial error over all measurable classifiers ([[The optimal robust error of a balanced binary task is half one minus its adversarial transport cost]]). For two Gaussians with opposite means and a common covariance it reduces the optimal loss to a convex program whose solution is the optimal error and is attained by a linear classifier ([[In the shared-covariance Gaussian model the optimal robust error is set by a convex program]]), and in Section 4.1 it studies what happens to the optimal classifier when the data and adversary geometries match or disagree ([[A mismatch between data and adversary geometry makes the optimal Gaussian classifier depend on the budget]]). It computes transport lower bounds for empirical image datasets and compares them with robust classifiers, and extends the Gaussian analysis to a sample-complexity lower bound under a Gaussian prior on the class mean. The characterization of Theorem 1 is exact over all measurable classifiers for binary classification with equal priors; the explicit Gaussian solution of Theorem 2 assumes a common covariance; the paper leaves non-Gaussian class conditionals and multiclass classification for future work, and its empirical bounds are compared with attacks rather than the true optimum.

**Optimal couplings and Wasserstein bounds** ([[pydi2020adversarial]]). The paper gives a new proof of the transport characterization for binary classification with $0$-$1$ loss and closed-set classifiers using Kantorovich duality, derives a lower bound in terms of the $s$-Wasserstein distance ([[The optimal adversarial risk is bounded below by a Wasserstein distance between the class conditionals]]), proves, for bounded-support class-conditional distributions, a necessary and sufficient threshold in the infinity-Wasserstein distance for the optimal adversarial risk ([[The optimal robust error is one half exactly when the infinity-Wasserstein distance is at most twice the radius]]), and computes optimal couplings and classifiers for univariate Gaussians, Gaussians with arbitrary means and variances, uniform distributions and triangular distributions. It also extends the bounds to convex and Lipschitz losses. The exact characterization is for balanced binary classification with $0$-$1$ loss; the authors state multiclass classification and a general coupling strategy for arbitrary distributions as open, report that the Wasserstein bounds are loose, and compute empirical lower bounds from finite samples. The authors ask whether there is a general coupling strategy, akin to the maximal coupling strategy for the total variation transport cost, that works for a broader class of distributions, and plan to investigate whether the version of transport in their Definition 2 is useful in other contexts and whether computational methods may be used to compute it in practice (Section 7).

**Concentration inequalities and dimension** ([[dohmatob2019generalized]]). The paper defines the quadratic transport-cost inequality and the blowup property, uses Marton's blowup lemma to pass from the former to the latter, and proves a class-conditional bound on robust accuracy in terms of the clean accuracy and the excess radius ([[Under a quadratic transport inequality the robust accuracy of a class decays after a critical radius]]). Its flat-space corollary ([[In flat Euclidean space the critical radius shrinks with the dimension in the infinity norm]]) gives the dimension scaling of the critical radius for norm-bounded threats, and its examples include log-concave densities on manifolds with a curvature lower bound, elliptical Gaussians, compact manifolds of positive Ricci curvature and concentric spheres. The theorem requires the transport inequality and a metric or norm threat model, excludes a classifier perfect on a class, and its empirical section is preliminary; the source says extending the theorem to more general distributions and threat models is open and suggests that a concentration modulus might characterize robust accuracy. As this page reads it, the theorem supplies a geometric condition under which robust accuracy decays after a critical radius; it does not state an exact frontier or compute the transport cost.

**An explicit feature model of the trade-off** ([[tsipras2019robustness]]). The paper constructs a binary task with one moderately correlated feature and many weakly correlated features, and proves a trade-off between standard and robust accuracy for every classifier on that task ([[Any classifier with high standard accuracy has low robust accuracy on the model with weakly correlated features]]). The source states that the trade-off is an inherent trait of the data distribution itself and not due to having insufficient samples (Section 2.1).
