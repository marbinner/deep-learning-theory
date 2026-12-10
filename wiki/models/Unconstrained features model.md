---
type: model
summary: "Last-layer features treated as free variables, the setting in which neural collapse is derived."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> The **unconstrained features model** replaces every layer of a classifier below the last one by one free variable per training example, so that the last-layer features, the classifier and the bias are optimized jointly. What remains is a non-convex problem in finitely many variables whose global minimizers can be written down: with the squared loss, gradient flow started inside an explicit subspace and with an initial classifier of rank at least $C-1$ reaches the simplex-ETF end state of [[Strong neural collapse|strong neural collapse]] ([[Gradient flow in the unconstrained features model converges to neural collapse]]); with the cross-entropy loss and weight decay and a feature dimension at least the number of classes, every global minimizer is a simplex ETF, and when it is strictly larger, every other critical point is a strict saddle ([[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF]], [[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]). [[mixon2022neural]] call the model "an extreme of sorts" in which [[Neural collapse|neural collapse]] can be derived rather than measured.

**The unconstrained features model** is the training setting in which the last-layer feature of every training example is itself a variable of training, optimized jointly with the last-layer classifier and the bias. [[mixon2022neural]] propose it as "a simple unconstrained features model in which neural collapse also emerges empirically", and study it to explain the emergence of neural collapse in terms of the landscape of empirical risk. [[zhu2021geometric]] take the same setting with the cross-entropy loss, a bias term and weight decay, and prove that its global minimizers are exactly the simplex-ETF configurations of [[The four properties of neural collapse|neural collapse]]; [[fang2021exploring]] derive the same setting from a network by peeling off the first $L-1$ layers, which they call the [[Layer-peeled model]], and use it to predict [[Minority collapse occurs in trained networks and lowers minority test accuracy|minority collapse]] on imbalanced data.

## Definition

![[Unconstrained features model (definition)]]

The setting has three ingredients: the free features, the classifier and the bias, and the loss and penalty on them. The conditions that the statements below hold under are the free features of the last layer, balanced class sizes, and the dimension of the feature space relative to the number of classes:

![[Unconstrained last-layer features]]

![[Balanced class sizes]]

![[Feature dimension at least the number of classes]]

The penalty is part of the setting each result states, not of the model itself. [[mixon2022neural]] take the squared loss with no penalty; [[zhu2021geometric]] the cross-entropy loss with weight decay on the classifier, the features and the bias; [[fang2021exploring]] the cross-entropy loss with the penalty written as constraints on the average squared norms of the classifier rows and of the features, which is their [[Layer-peeled model]].

## Why theory uses it

- **It drops the feature-learning problem.** A deep network's features are functions of the inputs and move as the parameters move; the model keeps only the last-layer features and the classifier, and lets each feature be any vector in $\mathbb{R}^m$. What is left is a non-convex problem in finitely many variables, small enough to characterize: its global minimizers can be written down, and for the cross-entropy loss every critical point can be classified.
- **It keeps the part of a network that neural collapse describes.** The four properties of [[The four properties of neural collapse|neural collapse]] are stated on the last-layer features and classifier alone, so a model of exactly those variables can in principle derive them. [[zhu2021geometric]] justify the simplification by the overparameterization of modern networks, which can approximate any function, and report that the phenomenon persists when overparameterized networks are trained on randomly generated labels.
- **The end state can be derived, not only measured.** [[papyan2020prevalence]] measured the four properties across datasets and architectures; the model turns the question into theorems about one loss surface. [[mixon2022neural]] write that studying the model provides "some explanation for the emergence of neural collapse in terms of the landscape of empirical risk", and [[zhu2021geometric]] prove the landscape result, whose consequence they report their experiments confirm: that the collapse does not depend on the choice of optimization algorithm.
- **It predicts a pattern that was not measured first.** [[fang2021exploring]] derive the model from a network by a Lagrangian argument, and the model then predicts that on imbalanced data the minority classifiers collapse to one vector as the imbalance ratio tends to infinity, and its numerical solution shows the collapse arriving at a finite ratio — a phase transition their experiments on VGG and ResNet networks then confirm.

## What it reproduces

### The squared loss: an explicit end state

With the squared loss and no penalty, the model has an end state that can be written down. [[Strong neural collapse]] is the algebraic condition on the classifier, the features and the bias that makes the classifier and the feature matrix of rank $C-1$, with the simplex geometry. Every state of it is a global minimum of the empirical risk, and it implies the four properties of [[The four properties of neural collapse|neural collapse]]:

![[Strong neural collapse attains zero empirical risk and implies neural collapse]]

The lemma states only one direction; the paper's Lemma 4 proves that on the subspace $\mathcal{T}$ the states of strong neural collapse are exactly the minimizers of the restricted risk. What reaches strong neural collapse from an arbitrary point of $\mathcal{T}$ is the gradient flow, started inside the subspace and with an initial classifier of rank at least $C-1$:

![[Gradient flow in the unconstrained features model converges to neural collapse]]

The theorem starts the flow inside a particular subspace; it does not show that gradient descent on a deep network, or flow from an arbitrary initialization, reaches it. [[mixon2022neural]] solve the flow of a modification of the risk, in which the residual is replaced by an approximation that keeps only the bias term, and show the initial trajectory approximately travels along the subspace; their Figure 2 measures the relative distance of the gradient-descent iterates to the subspace in a small run.

### The cross-entropy loss: a landscape

With the cross-entropy loss, a bias term and weight decay on the classifier, the features and the bias, the global minimizers of the model are exactly the simplex-ETF configurations:

![[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF]]

The theorem says what the minimizers are, not that an algorithm reaches them. The landscape result does: every local minimizer is a global one of that form, and every other critical point is a strict saddle, so that first-order and second-order methods converge to a global minimizer and stochastic gradient descent with random initialization almost surely does so:

![[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]

The result requires the feature dimension to be strictly larger than the number of classes. Whether it holds at equality is left open:

![[The strict-saddle property holds when the feature dimension equals the number of classes]]

The pattern is not an artifact of one optimizer. On ResNet18 trained on MNIST and CIFAR10 with the cross-entropy loss and weight decay, all four measured quantities fall to zero under SGD, Adam and L-BFGS:

![[Neural collapse occurs under SGD Adam and L-BFGS]]

The authors report that the three algorithms produce different test accuracies even though all of them collapse, so collapse on the training set does not determine generalization.

### Imbalanced data: a prediction that came true

The [[Layer-peeled model]] of [[fang2021exploring]] is the same setting with the penalty written as constraints on the average squared norms of the classifier rows and of the features, and without the bias. On balanced data its global minimizers exhibit neural collapse, as the theorems above say; on imbalanced data the model predicts a new pattern. When some classes have many more examples than others, the classifiers of the minority classes collapse to a single vector in the limit of an infinite imbalance ratio:

![[Minority classifiers collapse to a single vector when the imbalance ratio is large]]

The same paper reports that trained VGG and ResNet networks show the pattern, with a loss of accuracy on the minority classes:

![[Minority collapse occurs in trained networks and lowers minority test accuracy]]

## What it leaves out

- **No network learns its own features.** Every theorem above is about free last-layer features; none is about a network whose features are functions of the inputs that move as the parameters move. The model does not say that the layers below the last can be replaced by arbitrary features on every input; [[zhu2021geometric]] note that the assumption that a network can produce arbitrary features "implicitly requires a good optimization landscape in training the peeled-off layers", and [[fang2021exploring]] say their derivation of the layer-peeled model "lacks rigor". [[zhu2021geometric]] states its results for the simplified model and names the step to a network that learns its own features as a natural extension that it leaves open.
- **The features say nothing about a new input.** A feature map of the model is defined only on the training set, so the model has no test error and no generalization statement. [[mixon2022neural]] write that the choice of feature maps "has no hope of generalizing to a test set". The measurements that connect collapse to test accuracy are experiments on real networks, as on the [[Neural collapse]] page.
- **The statements are about the loss surface, not about a run.** The gradient-flow theorem starts inside an explicit subspace with a rank condition on the initial classifier; the landscape result says that the methods it names, started at random, converge, and gives no rate. The experiments of [[zhu2021geometric]] measure the trend of the four quantities on trained networks, not the theorems' hypotheses.
- **The bias and the penalty are idealizations.** Weight decay falls only on the last-layer variables, while in practice it is imposed on all the network parameters; [[zhu2021geometric]] justify this by the bound on the energy of the features through the energy of the weights at every layer, when the inputs are bounded. The bias is omitted by [[fang2021exploring]], and the penalty is written as norm constraints rather than as weight decay.
- **The dimension condition is open at equality.** The landscape result of [[zhu2021geometric]] needs the feature dimension strictly larger than the number of classes, because its proof constructs the negative-curvature direction inside the null space of the classifier matrix; the case of equality is a conjecture.

## See also

- [[Neural collapse]] for the phenomenon the model was built to explain, and the measurements that established it.
- [[Unconstrained features model (definition)]] for the setting itself, and [[Strong neural collapse]] for the end state of the squared-loss analysis.
- [[Layer-peeled model]] for the form of [[fang2021exploring]], with the penalty as constraints and imbalanced classes allowed.
- [[Linear regression]] for the linear model in which the same questions of selection among interpolating solutions have proved answers.
