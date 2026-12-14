---
type: phenomenon
summary: "Late in training, the last-layer features of each class collapse onto the vertices of a symmetric simplex."
home:
  - "[[Feature learning]]"
  - "[[Phenomena]]"
  - "[[Training dynamics]]"
prerequisites: []
frameworks: []
models: ["[[Unconstrained features model]]"]
status: partial
review: draft
---

> [!claim]
> During the terminal phase of training, the last-layer features of each class approach a single point, the centred class means approach the vertices of a regular simplex, and the classifier approaches a nearest-class-center rule.

**Neural collapse** is the name that [[papyan2020prevalence]] gave to four properties of the last-layer features and classifier that emerge together in the terminal phase of training, the phase that begins when the training error reaches zero and training continues towards zero loss. The properties are striking because they leave almost nothing free: up to a rotation and a scale it is the number of classes, not the architecture or the dataset, that determines the geometry of the last layer. They also connect the practice of training past zero error to a small number of analytically tractable models, in which the end state can be derived rather than measured.

## The phenomenon

The observation was formalized by [[papyan2020prevalence]] as four properties, which are stated as limits in training time: within-class variability collapses, the centred class means form a simplex equiangular tight frame, the classifier becomes proportional to the centred class means, and the classifier's decision becomes the nearest-class-center rule.

![[The four properties of neural collapse]]

The first property says that all features of a class approach one point, so the centred last-layer activations approach a matrix of rank at most $C-1$ ([[papyan2020prevalence]]). The second says that the $C$ centred class means are equally spaced on a sphere, at the largest equal angle that $C$ points can have. The third makes the classifier and the centred class means two copies of the same simplex, and the fourth turns the decision regions into the Voronoi cells of that simplex, which are isometric to one another ([[papyan2020prevalence]]).

The measurements that established the phenomenon, in [[papyan2020prevalence]], covered seven image-classification datasets and three convolutional architectures.

![[Neural collapse is prevalent across datasets and architectures]]

The same paper reports that test accuracy continued to rise, and that adversarial robustness improved, during the terminal phase on most of the dataset–network combinations, although two of the three ImageNet networks lost test accuracy ([[papyan2020prevalence]]). The four properties were measured as trends towards the limiting values, not as exact limits.

## The smallest model that shows it

The theorems about neural collapse replace the layers below the classifier by one free variable per training example. This keeps the last-layer features and the classifier, and drops the feature-learning problem that a deep network poses. The squared-loss analysis is that of [[mixon2022neural]]; [[zhu2021geometric]] analyse the cross-entropy version with weight decay.

![[Unconstrained last-layer features]]

The models in the literature ([[mixon2022neural]], [[zhu2021geometric]], [[fang2021exploring]]) usually also assume that every class has the same number of training examples.

![[Balanced class sizes]]

With the squared loss, the model has an explicit end state. Strong neural collapse is the algebraic condition on the classifier, the features and the bias that makes the classifier and the feature matrix of rank $C-1$, with the simplex geometry ([[mixon2022neural]]).

![[Strong neural collapse]]

Every state of strong neural collapse is a global minimum of the empirical risk, and it implies the four properties ([[mixon2022neural]]).

![[Strong neural collapse attains zero empirical risk and implies neural collapse]]

Gradient flow reaches it from an explicit subspace, provided the initial classifier has rank at least $C-1$ ([[mixon2022neural]]).

![[Gradient flow in the unconstrained features model converges to neural collapse]]

The theorem starts the flow inside a particular subspace and assumes a rank condition on the initial classifier, so it does not by itself describe gradient descent on a deep network ([[mixon2022neural]]).

## Explanations

Three kinds of explanation have been given, all inside simplified models. The first is an optimization landscape: for the cross-entropy loss with weight decay and a feature dimension larger than the number of classes, the global minima are exactly the simplex-ETF configurations, and there are no other local minima ([[zhu2021geometric]]).

![[Feature dimension at least the number of classes]]

![[Every global minimizer of the regularized cross-entropy loss in the unconstrained features model is a simplex ETF]]

![[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]

[[shen2024geometric]] also prove the [[The strict-saddle property holds when the feature dimension equals the number of classes|conjectured equality case]]. The feature dimension can equal the number of classes.

![[When the feature dimension equals the number of classes the regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]

The landscape result says that many first-order and second-order methods are guaranteed to converge to a global minimum, which the first result identifies with the simplex ETF, and that stochastic gradient descent with random initialization almost surely does so ([[zhu2021geometric]]). This is an explanation of why the end state is found, within the model, and not of why it is a good state for prediction.

The second explanation is a conditional theorem: if fixed features have collapsed within each class and their means form a simplex ETF, then the least-squares optimal classifier is automatically self-dual and agrees with the nearest class center ([[papyan2020prevalence]]).

![[Fixed last-layer features]]

![[Collapse of within-class variability and the simplex ETF imply self-duality and nearest-class-center decisions]]

This shows that the four properties are not independent: two of them force the other two for the least-squares classifier ([[papyan2020prevalence]]). It does not say that training produces the first two.

The third explanation is a design argument. If the class means are codewords, the within-class variability is white Gaussian noise, and the classifier is a linear decoder, then the codebook that maximizes the large-deviations error exponent is the simplex ETF, uniquely up to rotation ([[papyan2020prevalence]]).

![[The simplex ETF maximizes the error exponent of a linear decoder for Gaussian class means]]

This is a statement about an abstract coding problem ([[papyan2020prevalence]]). It says what an ideal designer of class means would choose when the noise vanishes; it does not say that gradient training solves that design problem.

## How robust is it?

The pattern does not depend on stochastic gradient descent alone. With ResNet18 on MNIST and CIFAR10, all four measured quantities collapse under SGD, Adam and L-BFGS ([[zhu2021geometric]]).

![[Neural collapse occurs under SGD Adam and L-BFGS]]

The three optimizers reach the same end state in the model's terms, but the authors report that they produce different test accuracies, so collapse on the training set does not determine generalization ([[zhu2021geometric]]).

Balance between the classes matters. When the classes have different sizes, the layer-peeled model of [[fang2021exploring]], which replaces weight decay by norm constraints on the features and the classifier, predicts a different end state.

![[Layer-peeled model]]

In the limit of a large imbalance ratio the minority classifiers coincide, so the network cannot tell the minority classes apart ([[fang2021exploring]]).

![[Minority classifiers collapse to a single vector when the imbalance ratio is large]]

The same pattern appears in trained VGG and ResNet networks, and it comes with a loss of accuracy on the minority classes ([[fang2021exploring]]).

![[Minority collapse occurs in trained networks and lowers minority test accuracy]]

There is a finite threshold for a related quantity. [[hong2024neural]] replace the norm constraints with penalties and ask when the minority classes give the same mean score vector.

![[Minority mean predictions coincide above a finite imbalance threshold]]

A second limit concerns the test distribution, and it was measured by [[hui2022limitations]]. Within-class variability collapses on the training set, but the same ratio of within-class to between-class variance does not approach zero on the test set.

![[Within-class variability collapses on the training set but not on the test set]]

A third limit concerns the value of the phenomenon. Across checkpoints of a pre-trained network, stronger training collapse went with worse transfer to a finer task ([[hui2022limitations]]).

![[More training collapse can mean worse transfer]]

## What is not understood

Every theorem above is about free last-layer features, fixed features, or the abstract coding problem; none is about a network that learns its own features. There is no derivation of neural collapse from the training objective of such a network; [[zhu2021geometric]] and [[fang2021exploring]] state their results for the simplified models, and their discussions treat the step to a network that learns its own features as open. The results on this page do not say how depth, width and weight decay control the terminal phase in a real network.

The relation to generalization is open. The measurements of [[hui2022limitations]] show that training collapse occurs without test collapse, and that more training collapse can accompany worse transfer, so the properties on this page are not by themselves an explanation of why a trained network predicts well. The authors conclude that neural collapse is primarily an optimization phenomenon, and they leave open what part of it, if any, bears on test performance.

[[fang2021exploring]] ask whether the minority classifier rows in the [[Layer-peeled model|layer-peeled model]] become exactly equal at a finite imbalance ratio. The finite threshold above concerns mean predictions under weight decay. It leaves the question about classifier rows under norm constraints unanswered.

## See also

- [[Low-rank bias]], for the tendency of trained representations to occupy few directions.
- [[Dimensional collapse]], for representations that use a subspace smaller than the space available.
- [[Implicit bias of gradient descent]], for the selection among interpolating solutions.
- [[Neural tangent kernel]], for the lazy regime in which features do not move.
