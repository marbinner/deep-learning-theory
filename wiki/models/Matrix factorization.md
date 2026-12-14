---
type: model
aliases: [Matrix factorization models, Factorized matrix regression]
summary: "Recovering a low-rank matrix through its factors, the testbed for implicit low-rank bias."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> Fitting a matrix through a product of factors, with no rank constraint and no penalty, is a non-convex problem whose gradient flow, from an initialization scaled to zero, was conjectured to converge to the solution of smallest nuclear norm, a [[Factorized gradient flow converges to the minimum nuclear norm solution|conjecture]] that holds for commuting measurements and that [[Gradient flow on a matrix factorization follows greedy low-rank learning and can miss the minimum nuclear norm solution|a later result]] refutes in general: the model separates the objective, which is linear in the matrix, from the parameterization, which is what selects among the many solutions that fit.

**Matrix factorization** is the model in which the unknown is a matrix and the fitted object is a product of factors of it. The matrix is measured through a linear operator, and the fit is done on the factors. Gunasekar et al. introduce it as "a first step toward understanding implicit regularization in complex models", because it is the smallest problem in which the question of what an optimizer selects among many solutions can be asked of a non-convex parameterization [[gunasekar2017implicit]]. The questions of the model are the hub of [[Implicit bias in matrix factorization]]: which matrix does gradient descent on the factors reach, and does that matrix have a small nuclear norm?

## Definition

The setting is [[Matrix factorization (definition)]] and its regression form is [[Matrix factorization regression]]: a positive semidefinite matrix $Z = UU^\top$ is fitted to linear measurements $v$ of matrices of the same size by minimizing the squared error $\lVert \mathcal{A}(UU^\top) - v \rVert^2$ in the factor $U$. Three sizes are in play. The matrix has side $D$ and the factor has $r$ columns, so the factorization has $Dr$ parameters; there are $k$ measurements. The regime of interest is $k \ll D^2$, which Gunasekar et al. write as $m \ll n^2$: the system is underdetermined, and many matrices fit the measurements exactly [[gunasekar2017implicit]]. When $r = D$ the product imposes no rank constraint beyond positive semidefiniteness, and the model is then exactly the unconstrained problem of fitting $Z$ itself, only parameterized differently. When $r < D$ the factorization also caps the rank at $r$.

The measurements need not come from a data set. Gunasekar et al. simulate the problem by generating random measurement matrices and setting the measurements to the values $\mathcal{A}(X^\star)$ of a planted positive semidefinite matrix $X^\star$, which is then what the fit tries to recover [[gunasekar2017implicit]].

Soudry et al. call this a two-layer network with linear activations and say it is perhaps the simplest deep model that can be studied in full [[soudry2018implicit]]. Gunasekar et al. view it the same way, as a two-layer network with linear transfer on which gradient descent on the entries of the factor is gradient descent on the weights of a network [[gunasekar2017implicit]]. What makes it small enough to analyse is that the solution set of the fitting problem is understood: the gradient flow on the factors stays on the manifold $\{ \exp(\mathcal{A}^\star(s))\, U_0 U_0^\top \exp(\mathcal{A}^\star(s)) : s \in \mathbb{R}^k \}$ when the measurement matrices commute, and the solutions that the limit selects are the ones the Karush–Kuhn–Tucker conditions of the nuclear norm problem pick out [[gunasekar2017implicit]].

> [!notation]
> - $s$ — a vector of coefficients on the measurements, indexing a point of the manifold above.

## Why theory uses it

- **It is the simplest non-trivial setting in which the question can be asked.** With more parameters than measurements there are many interpolating solutions, so the algorithm has to select one, and here the selection can be stated as a norm. In [[Linear regression]] the answer is the minimum Euclidean norm solution, which gradient descent from zero reaches [[hastie2022surprises]]; matrix factorization is the smallest non-convex model in which the analogous question has a form that can be stated and tested, and the answer there is a conjecture.
- **The objective is convex in the matrix and non-convex in the factor.** Fitting $Z$ directly is a convex problem; fitting $U$ in $Z = UU^\top$ is not. Yet when $r = D$ the two problems have the same solution set, so a difference in the solution that an algorithm returns is a difference caused by the parameterization alone. Gunasekar et al. put the point this way: the two problems are equivalent when $d = n$, "both with very high capacity", yet the non-convex modelling "induces a potentially much more useful implicit bias" [[gunasekar2017implicit]].
- **The selected solution can be written as the optimum of a convex problem.** Gunasekar et al. show that, for commuting measurement matrices, the limit of the gradient flow as the initialization goes to zero is a solution of the nuclear norm problem whenever it exists and fits the measurements, which is what [[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]] states.
- **The problems it covers are the standard ones.** Gunasekar et al. note that their setting covers matrix completion, in which each $A_i$ is an indicator of an observed entry, matrix reconstruction from linear measurements, and multi-task training, in which each column of the matrix is a predictor for one task and each $A_i$ has a single non-zero column [[gunasekar2017implicit]].

## What it reproduces

### The implicit bias is toward the minimum nuclear norm

The observations of the source are of two kinds: the reconstruction error of the fitted matrix, and its nuclear norm. In the experiments of Section 2 of [[gunasekar2017implicit]] the planted matrix is reconstructed well by gradient descent on the factor with an initialization close to zero and a small step size, even when the factorization is full size and the problem is underdetermined; the nuclear norm of the solution is then close to that of a rank-unconstrained minimum nuclear norm solution, even in a regime where reconstruction is not possible because there are too few measurements. The source is careful about what follows: it says that the choice of step size and initialization affects which solution is reached, and that it argues only that when the factor is full dimensional, the step size is small enough and the initialization approaches zero, gradient descent converges precisely to a minimum nuclear norm solution [[gunasekar2017implicit]].

The conjecture that states this is open in general.

![[Factorized gradient flow converges to the minimum nuclear norm solution]]

It is proved in one case, the commuting measurement matrices.

![[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]]

Both statements are about gradient flow with the initialization sent to zero, and both assume that the limit exists and fits the measurements. The empirical evidence the source reports for the general case is of three kinds: the nuclear norms of the solutions it computes on simulated matrix reconstruction and completion, with Gaussian, uniform and power-law measurements; an exhaustive grid search over every instance of a $3 \times 3$ symmetric matrix completion problem, which returns near-minimal nuclear norms at small initialization scales and a weaker trend at the largest; and the MovieLens 100k run, whose test error the source reports "merely to demonstrate the effectiveness of such a bias in this application" [[gunasekar2017implicit]].

### A second phase of its own

The model also carries a second, later dynamic, which needs an explicit penalty and is not part of the conjecture. [[boursier2025theoretical]] study gradient flow on a training objective with a small weight decay, and prove that the trajectory first follows the unregularised flow to the stationary manifold and then drifts along it, at a time of order one over the weight decay, by a flow that decreases the squared norm of the parameters.

![[Gradient flow with small weight decay has two timescales]]

They apply this to matrix completion: in the overparameterised setting the stationary points that are invertible matrices form a manifold, and along the slow drift the parameters minimise the squared parameter norm on it, which for a matrix product is half the nuclear norm of the reconstructed matrix; the paper reads this as a drift toward low-rank matrices; its Figure 2 shows the grokking pattern in a rank-three $20 \times 20$ completion run with gradient descent and weight decay $10^{-3}$, at the rank $r = 10$ of the factors that the setting $r = m + n = 40$ of the analysis does not cover [[boursier2025theoretical]]. The simulation is [[Grokking in matrix completion and a two-layer ReLU network]]: the training loss falls early, the test loss stays high while the parameter norm falls, and the singular values of the reconstruction other than the three of the ground truth decay to zero.

This second phase is the mechanism that the [[Grokking]] page describes; the model is one of the settings in which it is observed. The two biases are different: the nuclear norm bias of the conjecture is a property of gradient flow with no penalty and an initialization scaled to zero, while the drift of the second phase needs a weight decay that is not zero and acts after the interpolation point is reached.

## What it leaves out

- **The general conjecture is open.** Only the commuting case is proved, and the source's own analysis says why the general case is hard: without commutativity the gradient flow leaves the manifold that the commuting proof uses, and the residual control cannot be handled the same way [[gunasekar2017implicit]]. The conjecture is also conditional: it says what the limit is if it exists and is a global optimum that fits the measurements.
- **Finite step sizes and finite initializations can select other solutions.** The source states this itself, and its experiments show a gap between the nuclear norm of the gradient flow solution and the minimum for the largest initialization scales [[gunasekar2017implicit]]. The statements above are about the limit, not about a run.
- **A minimum nuclear norm solution need not be the best one to predict with.** Gunasekar et al. say that whether such a solution is good for reconstruction or learning is a separate question, already addressed by the literature on low-rank recovery [[gunasekar2017implicit]]. The model says nothing about how many measurements a given matrix needs, or about what the measurements are made of; the source assumes no structural property and does not assume that reconstruction is possible.
- **The bias of this model is a limit, not a run.** The statements take the initialization to zero and the training time to infinity; no bound at a finite size is part of them. The manifold the gradient flow stays on is not flat, so a finite step would leave it, and Gunasekar et al. say the bias here is more delicate than in convex gradient descent, where the bias depends on the step sizes taken [[gunasekar2017implicit]]. Soudry et al. put the same point for the model: the conjecture holds only for an initialization infinitesimally close to zero and infinitesimally small step sizes, while finite steps or a finite initialization reach other solutions [[soudry2018implicit]].
- **It is a model of a matrix, not of a network with non-linear features.** The activations are linear, so the model says nothing about feature learning, about the [[Lazy and rich regimes]] or about the geometry of a loss surface beyond the factorization itself. What a network of the same depth and width does is outside the model; the hub on [[implicit bias of gradient descent]] collects the network statements that exist.

## See also

- [[Matrix factorization regression]] for the regression form of the model, and [[Matrix factorization (definition)]] for the factorization itself.
- [[Implicit bias in matrix factorization]] for the bias that the model was built to study, and [[Implicit bias of gradient descent]] for the general question.
- [[Linear regression]] for the linear model in which the same question has a proved answer, and [[Minimum-norm interpolation]] for that answer.
- [[Grokking]] for the two-timescale phenomenon that the model also exhibits under weight decay.