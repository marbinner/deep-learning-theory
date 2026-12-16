---
type: concept
summary: "Removing the information about a concept that a linear readout could use, and what remains for a non-linear one."
home: "[[Interpretability]]"
prerequisites: ["[[Linear representation hypothesis]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Concept erasure edits a representation to remove the information about a chosen concept that a chosen class of predictors can read, and linear erasure is fully characterized by equal class-conditional means while nonlinear erasure remains only partial.

Concept erasure is the post hoc editing of a representation so that a specified concept, such as gender or part of speech, can no longer be recovered from it. The representation can be a static word vector, an activation at one layer of a network, or the input to every layer in turn; the edit is generally a function applied to the vector without retraining the model, and the concept is given by labels on a sample. The intended uses are fairness, by removing a protected attribute from a classifier's features, and interpretability, by removing a concept to observe how a model's behaviour changes. [[ravfogel2020null]] introduced the iterative nullspace projection procedure for the linear case, [[belrose2023leace]] derived the closed-form least-squares erasure [[belrose2023leace|LEACE]], and [[ravfogel2022kernelized]] and [[quirke2025slowing]] extend the question to nonlinear and quadratic predictors.

```figure
id: concept-erasure-equal-means
title: An affine erasure equalizes class means but classes can still differ in spread
about: A schematic of linear concept erasure in a plane of representation coordinates. The two dots on the left are the class-conditional means of *x* for classes *z* = e₁ and *z* = e₂, which differ along the cross-covariance direction drawn as the line between them. The arrow is an affine erasure that annihilates the cross-covariance direction, as [[An affine erasure produces linearly guarded features if and only if it annihilates the cross-covariance]] and [[Least-squares concept erasure]] say, and the dot on the right is the common mean that [[Linear guardedness is equivalent to equal class-conditional means]] requires. The two circles of different radii around that mean are the different spreads or covariances of the two classes that remain, which a nonlinear or quadratic predictor can still use, as the Intuition and the smallest model of the article say.
frame: 0 .. 12 | 0 .. 5.2
dot: (1.7, 3.55) | mean of class 1 | above
dot: (4.7, 1.65) | mean of class 2 | below
line: (1.7, 3.55) (4.7, 1.65) | cross-covariance | left
arrow: (5.5, 2.55) (8.05, 2.55) | affine erasure | below
dot: (9.7, 2.55) |
circle: (9.7, 2.55) | 1.25 | class 2 spread | right
circle: (9.7, 2.55) | 0.5 | class 1 spread | left
text: (9.7, 0.95) | equal class means
```

## Intuition

A concept is encoded in a representation when some function of the vector predicts the concept label. Which functions are allowed to count determines what erasure has to achieve. If only affine predictors are allowed, the question reduces to the first two moments of the representation and it is enough to remove the directions in which the class-conditional means differ. A linear probe can then do no better than a predictor that ignores the representation and outputs the class frequencies; the representation is said to [[Linear guardedness|linearly guard]] the concept.

This is a statement about a chosen family of predictors, not about the representation's information in every possible sense. A representation whose classes have equal means can still contain a nonlinear encoding of the concept, for example in differences of variances, in higher-order correlations, or in the arrangement of points around a common mean. A linear eraser that makes the means equal therefore need not prevent a flexible classifier or a kernelized adversary from recovering the label, and the experiments of [[ravfogel2022kernelized]] study gender-labelled GloVe representations in which gender is linearly separable and find that kernelized erasure does not transfer to different nonlinear adversaries or an MLP, though it reports some transfer to sigmoid and linear kernel adversaries.

Even within the linear family there are many erasures: any affine map whose null space contains the cross-covariance directions makes the output linearly guarded, and they differ in how much they damage the rest of the representation. [[Least-squares concept erasure]] singles out one affine map by requiring the expected squared edit to be as small as possible under every inner product, which makes its effect on other directions minimal in a precise sense. Applying such an erasure at every layer of a network is [[Concept scrubbing]].

## The smallest model that shows it

> [!notation]
> - $z$ — the random vector of concept labels, taking values in $\mathbb{R}^k$.

The simplest case is a discrete concept with one-hot labels $z$ and a representation $x$ whose only dependence on the concept is a shift of its mean. For any loss convex in the predictor, an affine predictor sees the class only through the class-conditional means, so when all classes have the same mean no affine predictor improves on the best constant predictor; conversely, if cross-entropy cannot be improved on by any affine predictor, the class-conditional means must coincide. With one-hot labels and every class of positive probability, equal class-conditional means are the same as zero cross-covariance between the representation and the labels.

In this setting the erasure problem can be solved directly. The disallowed directions are the columns of the cross-covariance matrix, and the cheapest affine edit that removes them is [[Least-squares concept erasure]]: de-mean and whiten the representation, project out the subspace correlated with the labels, unwhiten, and subtract the result from the input. When the label changes the spread of a class, the class-conditional covariance matrices differ, and the unconditional covariance is an average of them after de-meaning; a nonlinear or quadratic predictor can still detect the difference in covariance.

## Formal statement

The formal theory starts with a representation $x$ drawn jointly with one-hot concept labels $z$. The moment restrictions used by the results are recorded separately.

![[Representation with finite first moment]]

![[One-hot concept labels with positive class probability]]

![[Representation and concept labels with finite second moments]]

The central property is property-level guardedness against affine predictors.

![[Linear guardedness]]

For linear predictors that property admits several equivalent finite checks, and these checks characterize which affine maps are erasures.

![[Linear guardedness is equivalent to equal class-conditional means]]

![[An affine erasure produces linearly guarded features if and only if it annihilates the cross-covariance]]

The problem of choosing among all affine erasures is then a minimization of expected edit size. The quantity minimized is the expected squared norm of the difference between the edited and original representation.

![[Mean squared edit distance]]

The closed-form minimizer is [[Least-squares concept erasure]], which attains the same optimum for every positive semi-definite inner product at once.

![[Least-squares concept erasure minimizes the mean squared edit among affine erasures]]

The same idea extends from affine predictors to polynomial predictors when all class-conditional moments up to the polynomial degree agree, which is the starting point for [[Quadratic LEACE]].

![[Degree-N polynomial predictor]]

![[Equal class-conditional moments guard against polynomial predictors]]

## Evidence and limits

The linear theory is exact under its moment and label assumptions, but its guarantee is limited to affine predictors of the concept. The source of [[belrose2023leace]] states this limit and conjectures that nondestructively preventing a general nonlinear adversary from recovering the concept is intractable without detailed knowledge of the data-generating process. On real representations the gap is observable: a kernelized adversary recovers gender with high accuracy from linearly separable gender-labelled GloVe representations, and kernelized erasure fitted against one kernel does not prevent recovery by different nonlinear adversaries or an MLP, though the source reports some transfer to sigmoid and linear kernel adversaries.

![[Gender prediction accuracy on original GloVe representations is above 99 percent with every kernel]]

Protecting against a nonlinear adversary also does not generalize completely across predictor classes. In the experiments of [[ravfogel2022kernelized]], an erasure fitted against one kernel family can fail against another kernel family or an MLP, while some transfer to sigmoid and linear kernel adversaries is reported, and the authors conclude that exhaustive concept erasure against a diverse set of nonlinear adversaries remains open. The experiments there remove binary gender labels, which the authors note is not binary as a concept, and the gender-classification experiments use uncased GloVe word vectors, while the extrinsic evaluation uses BERT biography representations for profession prediction.

The empirical effect of erasure on a model's own task is separate from whether a probe can read the concept. [[belrose2023leace]] reports that scrubbing part-of-speech directions from every layer raises perplexity in the language models tested, while erasing a random subspace of the same rank has little effect, and interprets this as evidence that autoregressive language models rely on linearly encoded part-of-speech information.

![[Erasing linearly available part-of-speech raises language-model perplexity]]

Extending erasure to second moments is not automatically safer. Because [[Quadratic LEACE]] is class-dependent, the source of [[quirke2025slowing]] explains that it can inject information about the class label into higher-order statistics that networks may exploit; the experiments on image classification display a backfiring effect, and the authors recommend caution with quadratic erasure methods.

![[Quadratic erasure can inject higher-order information that networks exploit]]

The evidence also has a scope limit in the concepts studied. [[belrose2023leace]] evaluates part-of-speech and gender and calls for experiments on narrower concepts and on behavioural metrics in validating concept scrubbing.

## Relation to other ideas

Concept erasure is an edit of a representation followed by measurement of what changes in the model or in other predictors. For the hypothesis that concepts are encoded as linear directions or subspaces, see [[Linear representation hypothesis]]. In the linear case, [[Iterative nullspace projection]] removes the directions of a linear classifier that predicts the concept, iteratively, until no linear classifier does better than the majority class ([[ravfogel2020null]], Section 3). [[Least-squares concept erasure]] is a closed-form affine erasure whose output [[Linear guardedness|linearly guards]] the concept; its source defines linear guardedness against affine predictors for all nonnegative convex losses and notes that this definition is slightly more general than Ravfogel et al.'s, equivalent for cross-entropy ([[belrose2023leace]], Section 2 and Appendix G).

The source of [[belrose2023leace]] motivates concept erasure for interpretability as estimating the causal effect of a concept by attempting to remove it from a model's internal activations, and calls for experiments on narrower concepts and behavioural metrics in validating concept scrubbing (Sections 1 and 7). The source of [[ravfogel2022kernelized]] notes that neural networks need not encode concepts linearly and finds that erasure fitted in one kernel does not transfer to different nonlinear adversaries or an MLP, though it reports transfer to sigmoid and linear kernel adversaries (Sections 1 and 5.2). The source of [[quirke2025slowing]] explains that class-dependent quadratic erasure can inject higher-order information about the class label that networks may exploit, and its experiments on image classification display a backfiring effect (Sections 2.3 and 4).
