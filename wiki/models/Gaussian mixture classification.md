---
type: model
summary: A classification task whose inputs are a few Gaussian clusters with one label per cluster, a setting in which the Bayes-optimal error, the interpolation threshold and the effect of a penalty can be computed.
home: "[[Model systems]]"
prerequisites: ["[[Supervised learning setup]]"]
frameworks: ["[[High-dimensional asymptotics]]", "[[Statistical mechanics of learning]]"]
review: draft
---

> [!claim]
> Gaussian mixture classification labels a few Gaussian clusters, one label for each; in high dimension its Bayes-optimal error, the location of its interpolation peak and the effect of a ridge penalty are known, and the training of a linear classifier can be reduced to a self-consistent stochastic process for one scalar.

**Gaussian mixture classification** is supervised binary classification on inputs drawn from a mixture of Gaussian clusters, where every point of a cluster carries the same label. It is one of the simplest classification problems with structure in the data: the clusters give the labels a signal that a classifier can recover, and the overlap of the clusters sets a floor on the error that no classifier can go below. In the limit where the input dimension and the number of samples grow together, both that floor and the error of a fitted linear classifier can be computed, which is why the model is used to study interpolation, double descent and the role of regularization.

## Definition

The task is a mixture of Gaussian clusters with one label for each cluster.

![[Gaussian mixture classification task]]

Two variants are studied. In the two-cluster task the clusters are centred at $\pm v^\star/\sqrt{d}$ and the labels are the signs of the coefficients, so a linear classifier can separate the clusters when the noise is small enough. In the three-cluster task one cluster is centred at the origin and carries the label $-1$, so no linear classifier can reach a small error, and the source uses a quadratic ("door") activation instead ([[mignacco2020dynamical]], Section 2).

## Why theory uses it

The labels are a deterministic function of the cluster, so the best possible error is a property of the distribution alone and can be computed. That gives a benchmark against which a fitted classifier is measured, and it makes the model a setting in which the distance from a fitted classifier to the best one is a number and not a slogan.

The data also have just enough structure to be interesting and just little enough to be solvable. The clusters are Gaussian, so the inputs of a cluster are isotropic around its centre and the projections that a classifier sees are Gaussian; the labels are balanced, or have a known fraction, so the prior is a single number. In the high-dimensional limit the source's Theorems 1 and 2 express the empirical risk of a linear classifier through a few scalar order parameters, the overlap of the weight vector with the direction of the clusters and its squared norm, and those concentrate ([[mignacco2020role]], Section II.1). This is what makes the error of a fitted classifier computable in the limit.

The model is used in two ways. Statistically, it is a testbed for the interpolation threshold and for double descent: the number of parameters at which a linear classifier just fits the labels can be located, and the error on either side of it can be computed. Dynamically, it is a testbed for training: a single-layer network trained by stochastic gradient descent has a convex loss landscape in the two-cluster task and a non-convex one with spurious minima in the three-cluster task, and its whole trajectory can be reduced to a scalar process.

The floor on the error is known exactly in the two-cluster task.

![[The Bayes-optimal error of a two-cluster Gaussian mixture has a closed form]]

The formula makes the two regimes of the model explicit. When the noise variance is small the clusters are nearly separated, the argument of the Gaussian tail is large and the Bayes-optimal error is close to zero; when the noise is large the clusters overlap and the error approaches one half in the symmetric task. The source derives it by computing the posterior rule, which is linear in the input, with a bias that accounts for unequal cluster sizes (Appendix B).

A classifier that is not fitted by minimizing a loss can attain the same floor.

![[The Hebbian classifier attains the Bayes-optimal error on a two-cluster Gaussian mixture]]

This is the sense in which the model is solvable: the best possible error is reached by an estimator computed in one pass, and the question about a fitted classifier becomes how far it is from that pass.

## What it reproduces

The model reproduces the interpolation peak and its removal by regularization.

![[Ridge regularization removes the interpolation peak on a two-cluster Gaussian mixture]]

The peak is the double-descent peak of the model. The source locates it at the ratio at which the number of equations equals the number of parameters for the square loss, and at the separability threshold for the hinge and logistic losses, and it reports that the peak is smoothed and removed as the penalty grows (Section IV, Figure 2). The location of the threshold is the value of the ratio of samples to dimension at which the training data become linearly separable; the source derives it in its Proposition 2.

The model also reproduces the training dynamics of a single-layer network. The loss landscape is non-convex in the three-cluster task; in the two-cluster task the training accuracy can reach one while the generalization error stays away from zero; and the whole trajectory of stochastic gradient flow is described by a scalar process.

![[The trajectory of stochastic gradient flow on a Gaussian mixture is a self-consistent single-site process]]

The process is self-consistent because the kernels that drive it are averages over the same process; the source solves it by iterating between sampling the scalar and recomputing the kernels. The source expresses the generalization error of the two-cluster task through the magnetization and the squared norm of the weights (Eq. (24)), so the trajectory of the error follows from the trajectory of the scalar.

The model further reproduces the regularizing effect of a small batch. In the same setting, with the full-batch algorithm replaced by one in which only a fraction of the examples is active at each instant, the noise of the smaller batch lowers the error at long times.

![[A smaller batch lowers the generalization error of stochastic gradient flow on a Gaussian mixture]]

The source reports the effect in the two-cluster task, at a dimension of five hundred, with the training accuracy reaching one; the error is still bounded away from zero there, which is the interpolation regime of the model.

## What it leaves out

- **A linear classifier, not a network.** The static results are for a linear predictor, and the dynamic results are for a single layer. The source of the dynamical theory says the analysis can be extended to a network with a small hidden layer and leaves it for future work ([[mignacco2020dynamical]], Section 2); nothing here is a statement about a deep network.
- **Gaussian clusters, not natural data.** The inputs are isotropic Gaussian around each centre, so the only structure in the data is the position of the centres: the direction of the clusters is the whole signal.
- **Two or three clusters, with a fixed structure.** The labels are fixed by the cluster and the clusters have a known shape. A task in which the label depends on the input within a cluster, or in which the clusters are not Gaussian, is outside the model.
- **The dynamics are a heuristic.** The dynamical mean-field equations are derived by a saddle-point argument, not proved, and the source says so ([[mignacco2020dynamical]], Section 1). The static formulas for empirical risk minimization are proved by Gordon's inequalities; the Bayes-optimal error is an exact computation.
- **The threshold is asymptotic.** The location of the interpolation threshold and the error formulas are limits in which the dimension and the number of samples grow together. The source compares them with simulations at finite dimension, where the agreement is good but not exact.
