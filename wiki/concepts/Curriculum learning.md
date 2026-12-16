---
type: concept
summary: Ordering the training examples from easy to hard, and what is proved and observed about when that helps.
home: "[[Feature learning]]"
prerequisites: ["[[Linear regression]]", "[[Stochastic gradient descent]]"]
frameworks: []
models: ["[[Linear regression]]", "[[Teacher-student setup]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A curriculum presents the training examples in an order from easy to hard. In convex problems it provably accelerates stochastic gradient descent when the examples are ordered by the loss of the optimal hypothesis; in the deep networks where it was measured it speeds up early training, but a gain in final accuracy appears only on harder tasks, and in batch learning of a convex model it changes nothing unless the loss couples the phases.

**Curriculum learning** is a training strategy in which the examples are not presented in a random order but in a sequence that starts with the easy ones and gradually includes the harder ones, ending at the training distribution. The idea comes from teaching, where a curriculum introduces simpler material before the material that depends on it, and it has been studied in machine learning as a way to speed up stochastic gradient descent ([[weinshall2018curriculum]], Section 1). In non-convex problems a hint that curriculum learning might lead to statistically different minima comes from a connection between constraint-satisfaction problems and physics results on flow networks, which the paper cites; to its knowledge no direct result has been reported in the modern theoretical ML literature ([[saglietti2022analytical]], Section 1). The theory is developed in convex problems and in solvable teacher-student models; the evidence in deep networks is empirical and mixed, with a consistent speed-up and a final-accuracy gain that depends on the task ([[weinshall2018curriculum]], Section 3.2; [[saglietti2022analytical]], Section 1).

```figure
id: curriculum-hyperplane-steps
title: A step on an easy example points more nearly to the optimum than one on a hard example
about: A schematic of the geometry of one SGD step on one example, as the article's "The smallest model that shows it" draws it for linear regression with the squared loss: the two dashed lines are the hyperplanes in parameter space of an easy and of a hard training example, the set of parameters that fit each example exactly, the dot is the optimal parameters *θ* star, and the two arrows are one-step gradient moves, perpendicular to the hyperplane of the example they start from. The article says that the optimal parameters lie somewhere in the space, that an easy example is one whose hyperplane passes close to the optimum so that a step on it points more nearly towards the region where the optimum lies, and that a hard example's hyperplane passes far from the optimum and a step on it lands far from the optimum.
frame: -1.5 .. 9.5 | -1 .. 6.5
let: d = 0.6
curve: 0 .. 9 | d * x - 4 | | grey dashed
curve: 0 .. 9 | 2.5 - x | | grey dashed
arrow: (3.2, 5) (4.23, 3.29) | one step on the easy example | right
arrow: (3.2, 5) (1.79, 3.59) | one step on the hard example | left
dot: (7, 2.5) | *θ* star, the optimum | right
```

## Intuition

A curriculum is a schedule over the training distribution. At the beginning, the learner samples examples that are easy by some difficulty score more often than the training distribution would; as training proceeds, the bias is reduced, and at the end the examples are sampled as in ordinary training. The procedure leaves two choices open: how to score the examples, and how fast to remove the bias.

![[Stochastic curriculum learning]]

The score that the theory uses is the **ideal difficulty score**, the loss that the optimal hypothesis would have on the example. An example is easy, in this sense, when the best possible predictor already fits it well. The score is ideal because the optimal hypothesis is not known to the learner, so a practical curriculum has to estimate it, for example from the confidence of a classifier trained on a transferred representation ([[weinshall2018curriculum]], Section 3.1). A second score is the **local difficulty**, the loss of the current hypothesis on the example, which changes during training.

![[Ideal difficulty score]]

The two scores need not agree, and the theory separates them. An example can be easy for the optimal hypothesis and still be poorly fit by the current one, and an example that is hard for the optimal hypothesis can be one that the current hypothesis already fits. The source contrasts curriculum learning, which prefers globally easy examples, with hard example mining, which prefers examples that the current hypothesis fits badly (Section 1), and reads the correlation between the two scores as predicting which of the two rules helps on a task (Section 5).

The intuition for why easy examples can help is about the direction of the gradient. An easy example, by the ideal score, is one whose label is close to the prediction of the optimal hypothesis; the paper reports that the variance in the direction of the gradient step defined by easier examples is significantly smaller than that defined by harder ones, especially at the beginning of training ([[weinshall2018curriculum]], Section 2.3). For linear regression with the squared loss, the source proves that the expected convergence rate decreases monotonically with the ideal difficulty score ([[weinshall2020theory]], Section 3.1, Theorem 3.3).

## The smallest model that shows it

The smallest setting is [[Linear regression (definition)|linear regression]] with the [[Squared loss|squared loss]], trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] one example at a time. The parameters are a vector $\theta$, the prediction is $x^\top \theta$, and the loss on an example $(x,y)$ is $(x^\top \theta - y)^2$.

Each example defines a hyperplane in parameter space, the set of parameters that fit it exactly: $x^\top \theta = y$. A gradient step on that example moves the parameters perpendicular to this hyperplane, towards it. The optimal parameters $\theta^\star$ lie somewhere in the space; the distance from $\theta^\star$ to the example's hyperplane is the square root of the loss of the optimal hypothesis on that example, divided by $\lVert x \rVert$. An easy example is one whose hyperplane passes close to $\theta^\star$, so the perpendicular step on it lands close to the region where the optimum lies. A hard example's hyperplane passes far from $\theta^\star$: its projection on the step's line lies far from $\theta^\star$, and a step on it lands far from the optimum ([[weinshall2020theory]], Section 3.1, Lemma 3.1 and Figure 1).

The picture also shows why the local score matters. At a fixed ideal score, when the step size is small enough and the conditional density satisfies the bound `∂∇/∂Υ ≥ Ψ/Υ − Υ/Ψ` of Theorem 3.7, the expected convergence rate is larger when the current parameters are far from the example's hyperplane, so hard example mining can be the better rule once the ideal score is fixed ([[weinshall2020theory]], Section 3.2, Theorem 3.7).

## Formal statement

The quantity that the theorem bounds is the expected decrease in the squared distance to the optimal parameters in one step. It is defined for a fixed difficulty score, so that examples of different difficulty can be compared.

![[Expected convergence rate of SGD]]

The main theorem is for the convex problem. It says that the expected progress from an example is larger when the example's ideal difficulty score is smaller, under a symmetry condition on the data distribution.

![[The expected convergence rate of SGD decreases with the ideal difficulty score in linear regression]]

Read as a statement about sampling, the theorem says that a step on an easier example is expected to reduce the distance to the optimum by at least as much as a step on a harder one. The second corollary of Section 3.1 draws the curriculum conclusion: if the step size is small enough, the beginning of a curriculum-based run converges faster ([[weinshall2020theory]], Section 3.1). The theorem is about one step and a fixed current hypothesis; it does not by itself say that the final minimum, or the final test error, is better.

## Evidence and limits

The theory is developed for convex problems. Besides linear regression, the source proves the analogous monotonicity for binary classification with the hinge loss: for difficulty scores above the threshold $1-\cos\vartheta$ when $\cos\vartheta>0$, below it when $\cos\vartheta<0$, and for every score when $\cos\vartheta=0$ ([[weinshall2020theory]], Theorem 4.3). The linear-regression theorem follows from the gradient step itself, and only its second monotonicity, in the distance to the optimum, needs a bound on the step size; the hinge-loss theorem assumes a small step size and neglects second-order terms. The symmetric distribution of Eq. (7) is assumed for the linear-regression result, not for the hinge-loss one, and the appendix relaxes it in a Bayesian framework ([[weinshall2020theory]], Appendix A).

> [!notation]
> - $\vartheta$ — the angle between the current parameter vector and the optimal one, so that $\cos\vartheta$ is their cosine similarity.

Non-convex evidence comes from a solvable teacher-student model. The teacher is sparse, so only a fraction of its weights are non-zero, and a fraction of the input coordinates carries no information for the label; the difficulty of an example is the variance of its irrelevant coordinates. In the high-dimensional limit, in the setting of Figure 1c with an equal split of easy and hard examples, a curriculum that presents the easy examples first is the best of the three protocols throughout online training, but the advantage is mainly a speed-up.

![[Curriculum learning speeds up online learning in a sparse teacher-student model]]

The same model shows the limit of a curriculum when the data can be revisited. In batch learning with a convex loss, the final minimum is fixed by the last slice alone, so a curriculum changes nothing unless the loss itself is modified to couple the phases.

![[A curriculum has no effect in batch learning of a convex teacher-student model without a coupling between phases]]

The paper's proposal for the batch setting is an elastic coupling between successive phases, a Gaussian prior centred on the previous phase's solution, which it analyses with the replica method ([[saglietti2022analytical]], Section 4). The statement above is the no-coupling case; the coupling is a modification of the algorithm, not a property of the data order.

In deep networks the evidence is empirical. The paper that studies a transfer-learning curriculum ranked examples by the margin of an SVM on a pre-trained representation and trained convolutional networks on CIFAR-100 subsets and STL-10. It reports a speed-up at the beginning of training in every setting, and a final-accuracy gain only when the task was relatively difficult.

![[Curriculum learning by transfer learning speeds up early training and helps generalization on harder tasks]]

Three limits follow from these results. First, the ideal score is not available to a learner, and the empirical curriculum uses a proxy whose relation to the ideal score is not established ([[weinshall2018curriculum]], Section 3.1). Second, the convex theorem and the teacher-student analysis are about their own models; neither is a theorem about deep networks. Third, the empirical gain in final accuracy depends on the task and the network, and the paper reports that curriculum learning is least affected by excessive regularization ([[weinshall2018curriculum]], Section 3.2). The teacher-student paper also reports that a large initialization can make the anti-curriculum the best protocol ([[saglietti2022analytical]], Section 3), and its introduction notes that curricula are often only moderately effective in machine learning, in contrast to their role in animal learning ([[saglietti2022analytical]], Section 1).

> [!warning] What the evidence does not show
> No result here says that a curriculum improves the final test error of a deep network in general. The proved statements are for convex losses, the teacher-student statements are analytical predictions in a high-dimensional limit, and the deep-network statement is an observation on two image data sets and two convolutional architectures ([[weinshall2020theory]]; [[saglietti2022analytical]]; [[weinshall2018curriculum]]).

## Relation to other ideas

A curriculum is one of several ways to change the distribution of the training examples without changing the model. **Hard example mining** does the opposite at the level of the local score: it prefers examples on which the current hypothesis has a large loss. The convex analysis says the two rules are not contradictory, because they act on different scores, and it predicts which one helps from the correlation between the two ([[weinshall2020theory]], Section 5). **Self-paced learning** also uses the current loss, but makes the weighting part of the objective rather than a fixed schedule; the source contrasts the two ([[weinshall2020theory]], Section 1).

For hierarchical targets, the [[Staircase property]] describes targets whose monomials can be ordered so that learning one makes the next easier, and [[Saddle-to-saddle dynamics]] describes the plateaus that this produces. The paper on the staircase relates this to the idea of ordering examples: SGD on such targets implicitly implements an adaptive curriculum, picking up the low-level features first, and picking them up makes the higher-level features easier to learn ([[abbe2023leap]], Section 1).

The empirical curriculum is a form of transfer: the difficulty ranking comes from a classifier trained on a different task, and only the ranking, not the representation, is transferred to the smaller network ([[weinshall2018curriculum]], Section 3.1).

What remains open is the step from the solvable models to deep networks: which difficulty score a practitioner should use, whether the speed-up survives at large scale, and when the final accuracy, rather than only the early progress, improves. The papers here state the convex and teacher-student answers and report the deep-network observations, but none proves the general case ([[weinshall2020theory]]; [[saglietti2022analytical]]; [[weinshall2018curriculum]]).
