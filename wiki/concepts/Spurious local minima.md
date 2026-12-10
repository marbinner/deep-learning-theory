---
type: concept
summary: "Local minima of a training objective that are not global: when a non-convex objective provably has them, when it provably does not, and when that is only conjectured."
home: "[[Optimization]]"
prerequisites: ["[[Loss landscape]]", "[[Critical points and saddle points]]"]
frameworks: []
models: ["[[Two-layer network]]", "[[Deep linear network]]", "[[Unconstrained features model]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Spurious local minima are local minima of a training objective that are not global; whether an objective has them depends on the model, and this page states where their existence is proved, where their absence is proved, and where it is only conjectured.

A **[[Spurious local minimum|spurious local minimum]]** is a point at which the training objective cannot be lowered by a small change of the parameters but whose value is above the global minimum: the objective is locally smallest there and smaller somewhere else. The distinction matters because a local search that stops at such a point never reaches the global minimum, so a theorem that none exist is a guarantee about the landscape, and a theorem that some do is a warning that the landscape alone does not explain why training succeeds. The two questions that the subject keeps apart are whether the objective has a spurious local minimum, which is a property of its geometry, and whether a training algorithm reaches one, which depends on the algorithm and its initialization.

The record is mixed, and this page keeps it model by model. Spurious local minima are proved to exist for a two-layer ReLU network on the expected squared loss at widths of six to twenty units ([[Two-layer ReLU networks have spurious local minima]]), and they are proved absent for a deep linear network of any depth of at least two weight matrices and any width, under a full-rank condition on the training data ([[Every local minimum of a deep linear network is a global minimum]]) and for the unconstrained features model with the cross-entropy loss and enough feature dimensions ([[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]). On the side of the two-layer network, the source also reports how often gradient descent reached a spurious local minimum ([[Gradient descent often converges to spurious local minima in two-layer ReLU networks]]) and conjectures that enough extra units remove them ([[Mild over-parameterization removes spurious local minima in two-layer ReLU networks]]); that conjecture is open.

## Intuition

At a local minimum the gradient of the objective vanishes and the loss cannot be lowered by a small step. In a convex objective that is enough for the point to be global, and in a non-convex one it is not. The loss of a network is non-convex even when every layer is linear: it is a polynomial of degree twice the depth in the entries of the weight matrices, and the objective is neither convex nor concave ([[Every local minimum of a deep linear network is a global minimum]], part (i)). The question of spurious local minima is whether that non-convexity is benign or whether it puts a valley above the global one.

Three distinctions keep the question from being confused with its neighbours.

- **A different parameter vector is not a spurious minimum.** A permutation of the hidden units of a network, or the rescaling of two adjacent layers, gives another parameter vector that computes the same function and has the same loss. Those points are global minima when the original is one. Spuriousness is about the value of the objective, not about the parameters being different; [[Spurious local minimum|the definition]] compares the value with the infimum, and a point at the global value is not spurious whatever its position.
- **A critical point need not be a local minimum.** A critical point at which the Hessian has a negative eigenvalue is a [[Strict saddle|strict saddle]], and it is a different kind of obstruction: the loss falls in some direction there, so a small step can lower it. The unconstrained features result on this page proves that every non-global critical point is of that kind, which is stronger than saying that every local minimum is global ([[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]).
- **Existence is not reachability.** A spurious local minimum can exist in a landscape that no run of gradient descent approaches, and a run that stops early at a high loss is not by itself a spurious local minimum. The first is a statement about the objective; the second is a statement about the algorithm and its initialization, and [[Gradient descent often converges to spurious local minima in two-layer ReLU networks]] is of the second kind.

The statements on the page differ in their architecture, their target and their data, and the page does not carry a conclusion from one to another. A theorem for a deep linear network is not a theorem for a ReLU network, and a theorem for the unconstrained features model is not one for a deep network; the model system is part of each statement.

## The smallest model that shows it

The smallest model in which a source on this page proves existence is the **two-layer ReLU network with a unit readout** at $q = m = 6$. The target is a network of the same kind with six orthonormal weight vectors in $\mathbb{R}^6$, the inputs are standard Gaussian, and the objective is the expected squared loss. [[Two-layer ReLU networks have spurious local minima|The theorem]] says that this objective has a spurious local minimum. The source's Example 1 gives one parameter matrix for the case: its six columns are the weight vectors of the six units, most of the units are close to the target units in most coordinates, and many entries are equal. The point is a strict local minimum, and its value is above zero, which is the value of the target. The source reports that its technique found no local minimum for $q, m < 6$, so six is the smallest width at which it found one, and $(8,9)$ the smallest pair with $m > q$ for which it found such a point (Remark 1 and Examples 1 and 2).

A model in which the answer is the opposite is the **deep linear network**, where the loss is non-convex but, under the data condition below, no spurious local minimum exists. Take a network whose layers are linear, $f(x;\theta) = W^{(L)} \cdots W^{(1)} x$, and the squared loss. The composite map is one matrix, so the model can represent no function that a single matrix cannot; what depth changes is the parameterization, and the loss becomes a polynomial of degree $2L$ in the weights. Under [[Full-rank inputs and target with distinct covariance eigenvalues|the full-rank condition on the training data]], [[Every local minimum of a deep linear network is a global minimum|the theorem]] says that every local minimum is global, for every depth of at least two weight matrices and every width. The proof shows why: at a critical point with a positive semidefinite Hessian the composite map is either the least-squares fit of the labels, when the residual is orthogonal to the inputs, or that same fit projected onto the leading eigenvectors of the target covariance, at the rank of the smallest hidden width; both are global minima of the same loss. The non-convexity is real, but it lies in the parameterization and not in the set of values the objective attains.

The two models show the two sides: a deep linear network of at least two layers, under the full-rank condition on its training data, has no spurious local minimum, and a two-layer ReLU network with six units has one. The two statements differ in the non-linearity, the realizable target and the Gaussian data; the page does not test which of them matters.

## Formal statement

The existence side is the theorem for the two-layer ReLU network. It is stated for the expected loss over the input distribution and for a target that the trained architecture can represent exactly, and it covers finitely many widths.

![[Two-layer ReLU networks have spurious local minima]]

The theorem is computer-assisted and its proof is for the sizes in its statement: six to twenty units when the trained and target widths are equal, and the pairs $(8,9)$, $(10,11)$, $(11,12)$, and so on to $(19,20)$ when the trained network has one more unit than the target; the pair $(9,10)$ is not among them. It says that a spurious local minimum exists, and not that it is common, and it says nothing about the empirical loss on a finite sample or about a training algorithm. The source extends the conclusion to any input dimension larger than the target width, and to target vectors drawn at random from a Gaussian, which are approximately orthogonal in high dimension.

Whether a training run reaches such a point is a separate question, and the source answers it experimentally.

![[Gradient descent often converges to spurious local minima in two-layer ReLU networks]]

The finding is about the runs the source made: 1000 gradient descent runs for every pair of widths up to twenty, from a Gaussian Xavier initialization, with a fixed step size and a gradient-norm stopping rule. In those runs the fraction that reached a certified spurious local minimum rose with the size of the network, and none was found once the trained network had at least two more units than the target. It is an observation about those runs, not a theorem about all runs or all sizes, and the source says that local minima might still exist at larger sizes.

The boundary that the experiments suggest is the source's conjecture.

![[Mild over-parameterization removes spurious local minima in two-layer ReLU networks]]

The conjecture is that once the trained network is sufficiently wider than the target, the objective has no spurious local minima. It is open; the experiments are its evidence and cover only the widths that were tried. The statement is positive for the two-layer ReLU model, and no source on the page proves it.

The absence side has two theorems. The first is for the deep linear network, at every depth of at least two weight matrices and every width.

![[Every local minimum of a deep linear network is a global minimum]]

The theorem's conditions are on the training data, not on the widths: the input Gram matrix and the input-output cross-covariance have full rank, the output dimension does not exceed the input dimension, and the target covariance has distinct eigenvalues. It is a statement about the loss surface, not about an algorithm: it does not say that gradient descent converges to a global minimum, only that if it converges to a local minimum then that minimum is global. The source also proves that every non-global critical point is a saddle, and that a network with at least two hidden layers has saddle points at which the Hessian has no negative eigenvalue, which the source calls "bad" saddle points (Corollary 2.4 and the paragraph that follows it).

The second is for the unconstrained features model, where the last-layer features are free variables rather than the output of a trained network.

![[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]

In that model the feature dimension is strictly larger than the number of classes, the classes are balanced, and weight decay acts on the classifier, the features and the bias. Every local minimizer is a global simplex-ETF minimizer, and every other critical point is a strict saddle. The result is about the last layer of a network with the layers below it removed, not about a deep network trained end to end; the source's experiments compare trained networks with the model, and they do not prove that the model's landscape is the landscape of a deep network.

## Evidence and limits

The evidence on the page is of three kinds and the three do not carry the same weight.

**Proved.** The existence theorem for the two-layer ReLU network is a proof by computer-assisted verification at finitely many sizes, and the code that performs the verification is published ([[safran2018spurious]], Section 4.1). The absence theorem for the deep linear network is an ordinary proof for every depth of at least two weight matrices and every width under its data condition ([[kawaguchi2016deep]], Appendix B). The absence theorem for the unconstrained features model is an ordinary proof for a feature dimension strictly larger than the number of classes ([[zhu2021geometric]], Appendix C). The three are theorems about the loss surface of their own model; none of them is a statement about the loss of a deep nonlinear network trained on data.

**Observed.** The finding that gradient descent reaches spurious local minima is an observation about 1000 runs for each pair of widths, from one initialization scheme and one step size. It says that the points are not unreachable in that procedure, and it does not say that every procedure reaches them or that the points are absent for other sizes. The source's comparison of widths is the evidence for its conjecture, and the paper says that the zero for $m \ge q+2$ may not persist beyond the widths it tried (Section 3).

**Conjectured.** That sufficient over-parameterization removes spurious local minima from the two-layer ReLU objective is open. It is supported by the experiments above and by no proof; the source states it as a conjecture, and the page keeps it as one.

The limits of the whole subject are these. The positive theorem for a nonlinear network is for one architecture, a realizable target and the expected loss, at finitely many widths. The absence theorems are for a linear network and for a model of the last layer, and neither is a deep nonlinear network. Nothing on the page covers a two-layer ReLU network with more units than the theorem's sizes, and nothing covers a deep ReLU network at all. Whether the conjecture is true, and what a proof would need beyond the widths tried, is open.

## Relation to other ideas

The question is the local version of the connectivity of the loss landscape. If every level set of the objective is connected, then every strict local minimum is global, because a path from a strict local minimum to a lower point that stays at or below its value would leave the point through points of no higher value, which contradicts strictness; this is the implication that [[Loss landscape]] states and that [[freeman2016topology]] proves as Proposition 2.1 for strict local minima. The two-hidden-unit example of [[freeman2016topology]] is a disconnection of the level sets: it shows that two low-risk parameter vectors are separated by a barrier, which is a statement about paths and not about the existence of a valley above the global value. [[A single-hidden-layer ReLU network is asymptotically connected|The asymptotic connectivity of a wide single-hidden-layer ReLU network]] is the positive side of the same question: it is a statement about paths from which, by Proposition 2.1, the absence of non-global strict local minima follows in the limit.

[[Critical points and saddle points]] is the neighbouring page. A non-global critical point that is neither a local minimum nor a local maximum is a saddle. The unconstrained features theorem proves the stronger statement that every non-global critical point is a strict saddle; the deep linear theorem proves only that every non-global critical point is a saddle, and in a network with at least two hidden layers some of those saddles have no negative eigenvalue. The note of the unconstrained features result records the consequence that the source draws: many first-order and second-order methods then converge to a global solution. [[Strict saddle|The definition of a strict saddle]] is where the two subjects meet.

The deep linear theorem is a result about the landscape of a matrix factorization, and [[Matrix factorization]] is the model page for that family; [[Deep linear network]] is the model page for the network itself. The two-layer result is about one of the simplest non-trivial non-linear architectures, and [[Two-layer network]] is its model page. The unconstrained features model is the model page for the last-layer reduction, and [[Unconstrained features model]] states what it keeps and what it drops.

What is open is the conjecture and the general question behind it: a proof that over-parameterization removes spurious local minima from a two-layer ReLU network, and a no-spurious theorem for a nonlinear network of depth greater than one that is trained on data. The page states no result of either kind.