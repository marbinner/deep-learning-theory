---
type: phenomenon
summary: Independently trained solutions of a neural network are joined by curves of low loss, even though the straight line between them is not.
home:
  - "[[Optimization]]"
  - "[[Phenomena]]"
prerequisites: ["[[Loss landscape]]", "[[Critical points and saddle points]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Two networks trained independently from different initializations are joined by a simple curve in weight space along which the training loss stays close to its value at the two networks and the test error stays low, although the straight line between them does not.

**Mode connectivity** is the empirical observation that the low-loss region reached by training a deep network is not a collection of isolated basins. [[garipov2018loss]] and [[draxler2018essentially]] reported it independently in 2018: each connected pairs of networks trained from different random initializations by a curve in weight space, and found that the loss along the curve stays close to the loss at its endpoints. The observation matters because the straight line between two trained solutions is not a path of low loss, so a one-dimensional interpolation does not describe the low-loss region. Both papers propose to think of minima as points in a low-loss region rather than as the bottoms of separate valleys ([[garipov2018loss]], Section 7; [[draxler2018essentially]], Section 6), and [[draxler2018essentially]] state that the minima form one connected component (Section 6).

## The phenomenon

[[garipov2018loss]] fix two networks, trained from different random initializations with the same hyper-parameters, as the endpoints of a curve and choose the curve from a simple family by minimizing the average training loss along it. The family is a polygonal chain with one bend, or a quadratic Bezier curve; the bend or the middle control point is free, and the parameters of the two endpoint networks are not changed.

![[Connecting curve between two parameter vectors]]

The paper then reports the loss and error along the best curve it finds, for each architecture, next to the same quantities along the straight line between the endpoints ([[garipov2018loss]], Table 2).

![[Independently trained networks are joined by curves of nearly constant loss]]

The straight line is the natural baseline, and it does not stay at low error. For VGG-16 on CIFAR-10 the test error at the midpoint of the line segment reaches 90%, while the curves found by the procedure stay within a few points of the endpoints ([[garipov2018loss]], Section 4). The curves are not unique, and the test error is higher at some points on some of them; Table 2 of the paper lists the minimum, maximum and average of the loss and error along every curve.

A second measurement uses a different notion of the best path. [[draxler2018essentially]] look for the path between two minima that minimizes the largest loss along it, rather than for the best curve in a chosen family.

![[Minimum energy path]]

They approximate that path with AutoNEB, an algorithm from molecular statistical mechanics that relaxes a chain of intermediate parameter vectors: the loss force acts only perpendicular to the path and the intermediate points are redistributed along it. The highest loss on the resulting path is an upper bound on the loss at the highest point of the minimum energy path between the two minima ([[draxler2018essentially]], Section 3.1).

![[Minimum energy paths between trained networks have almost no loss barrier]]

The two procedures answer different questions. Garipov et al. search within a family of simple curves and report the loss and error along the best curve they find; Draxler et al. approximate a path that minimizes the largest loss and report that largest loss. Both find curves whose highest training loss is close to the loss at the endpoints on the deep architectures they study ([[garipov2018loss]], Section 4; [[draxler2018essentially]], Section 4.3).

## The smallest model that shows it

If the loss were convex in the parameters, any two minimizers would be joined by the straight line between them, and the loss along it would not exceed the value at the endpoints. The training loss of a network is not convex, and the straight line between two trained networks is exactly where the observation fails: on CIFAR-10 the test error at the midpoint of the segment reaches 90% for VGG-16 ([[garipov2018loss]], Section 4). The phenomenon is interesting in a model where two low-loss parameter vectors are separated by a region of high loss.

[[freeman2016topology]] give such a model with one hidden layer and two hidden units. The inputs are drawn from a mixture of two Gaussians in the plane and the targets depend on which component generated the input; a single-hidden-layer ReLU network with two hidden units can fit the data with either of two parameter vectors, obtained by exchanging the two hidden units and their readout weights, and both have arbitrarily small risk as the mixture components become concentrated. Every path between the two arrangements passes through a first-layer matrix of rank one, at which the risk is at least $1/2$ (Section 2.3.1). With two units the swap cannot be made without crossing a region of high loss.

Adding one unit removes the barrier. [[draxler2018essentially]] describe a network that fits XOR with two hidden units, Alice and Bob. Exchanging the two units, together with their readout weights, gives another minimum, and any path between the two misclassifies at least one training point. With a third unit, Charlie, the network can move continuously: Charlie takes over Bob's role, Bob moves to Alice's role, Alice takes over from Charlie, and Charlie is switched off. If the readout adjusts its weights so as to ignore the unit in transition, every network on the path classifies the data as well as the two minima (Section 5.2). The extra unit is a place to put the weight vector that is being moved, and the construction shows why the barrier depends on width.

## Explanations

Two explanations are offered by [[draxler2018essentially]], and both require the network to have parameters to spare. The first is redundancy: the loss is unchanged by permuting the hidden units of a layer, and a permutation can be carried out continuously if there is an extra unit to hold the place of the one that moves, as in the Alice–Bob–Charlie construction (Section 5.2). The second is resilience: a change in one parameter can be absorbed by adjusting the others, so a path can perturb parameters one at a time and let the rest relax (Section 5.1). The paper presents both as qualitative arguments, not as theorems.

Two measurements support the role of spare capacity. [[draxler2018essentially]] find that the barriers between minima become smaller as the networks become deeper and wider (Section 4.3). [[garipov2018loss]] vary the sizes of the fully connected layers of a network with three convolutional and three fully connected layers over a range of sizes and find that the gap between the worst training loss on the curve and the loss at the endpoints shrinks as the network grows, while the length of the curve relative to the straight line also falls (Appendix A.7). The measurements are about [[overparameterization]]: both papers attribute the ease of traversing the low-loss region to spare capacity ([[draxler2018essentially]], Section 5; [[garipov2018loss]], Appendix A.7).

The rigorous statement in these papers is for a single hidden layer. [[freeman2016topology]] prove that any two parameter vectors of a one-hidden-layer ReLU network whose risk is at most some level are joined by a path on which the risk is at most that level plus a gap, and that the gap goes to zero as the width grows, at the rate $m^{-1/d}$.

![[A single-hidden-layer ReLU network is asymptotically connected]]

The theorem is about the risk on the data distribution, not the training loss on a finite sample, and it constructs a path without saying that a training algorithm finds it ([[freeman2016topology]], Sections 2.3 and B.4). It shows the sense in which width is what pays for connectivity: the source's two-unit example has no path between its two low-risk parameter vectors that stays at low risk, and the theorem says that the gap can be made arbitrarily small as the width grows.

Two later results extend the proved picture for shallow networks. With one hidden layer, first-layer weights in the Euclidean unit ball and an $\ell_1$-penalized readout, under inputs of finite second moment and a loss convex and globally Lipschitz in the logit, with finite expected absolute value at zero and a uniform lower bound on the expected risk, on the expected risk and for every fixed level above $e_\infty$, the excess loss needed to join two points of the sublevel set decays as $m^{-1/(d-1)}$ for input dimension $d\ge2$ and sufficiently large width, and vanishes for $d=1$ for every $m\ge4$ ([[With one hidden layer the barrier between points of a sublevel set decays with the width]]). In a realizable two-layer ReLU teacher-student model with orthonormal teacher weights, a unit-readout and bias-free student under the squared loss, and inputs uniform on the unit sphere in $\mathbb{R}^d$, any two global minima of the population risk are joined by a path of at most four linear pieces inside the zero-loss manifold once the student width is at least twice the teacher width minus one ([[Any two global minima of a wide two-layer ReLU teacher-student network are joined inside the zero-loss manifold]]).

![[With one hidden layer the barrier between points of a sublevel set decays with the width]]

![[Any two global minima of a wide two-layer ReLU teacher-student network are joined inside the zero-loss manifold]]

A path on which the accuracy is at least as good as the lower of the two endpoint accuracies can be made trivially for a convolutional ReLU network without batch normalization by scaling the weights and biases of the network towards zero along a particular path: at every nonzero scale the predicted labels of the network, and hence its accuracy, are unchanged, but the training loss rises substantially along the path ([[garipov2018loss]], Appendix A.8). The curves that [[garipov2018loss]] find are not of this kind; the networks on them make different predictions.

![[Networks along a connecting curve make diverse predictions]]

## How robust is it?

The observation has been reproduced across architectures and data sets. [[garipov2018loss]] report it for VGG-16, ResNet-158 and Wide ResNet-28-10 on CIFAR-10, VGG-16 and ResNet-164 on CIFAR-100, a fully connected network on MNIST and a recurrent network on PTB (Tables 2 and 3). [[draxler2018essentially]] report it for basic CNNs, ResNets-20 to -56 and DenseNets on CIFAR-10 and CIFAR-100, with ten minima per architecture (Section 4).

The endpoints need not be trained in the same way. [[gotmare2018using]] connect a VGG-16 on CIFAR-10 trained with SGD to six variants that differ from it in one respect each: a batch size of 4000 instead of 100, the Adam optimizer, a linearly decaying learning rate, a smaller weight decay, a larger initialization scale, and no data augmentation. They report a high-accuracy curve for each of the six pairs within a few epochs of curve training (Section 3). This is a workshop paper with one architecture and one data set.

The paths are not especially long or complicated. In [[draxler2018essentially]] they are between 50% and 2.5 times longer than the straight line between the minima, and each coordinate follows a smooth trajectory, with the largest deviation near the highest point of the path (Section 4.4). The curves are not unique: [[garipov2018loss]] find two polygonal chains for the same endpoints whose turning points are 29.6 apart while the endpoints are 50 apart (Section 4), and [[draxler2018essentially]] note that AutoNEB can stop at a local minimum energy path (Section 3.2). Curve finding also costs computation: the source says AutoNEB costs about as much as training the network once, and the curve-finding procedure of Garipov et al. usually adds less than 50% to the time of an epoch ([[draxler2018essentially]], Section 3.2; [[garipov2018loss]], Appendix A.1).

The test error along a path is not exactly constant. For the deep architectures of [[draxler2018essentially]] it increases by at most 0.5 percentage points on CIFAR-10 and 2.2 points on CIFAR-100 (Section 4.3); in the table of [[garipov2018loss]] the largest maximum among the curves is 31.23% for the Bezier curve on VGG-16 with CIFAR-100, while the polygonal chain on Wide ResNet-28-10 with CIFAR-10 reaches 10.38% against 4.49% and 4.56% at the two endpoints (Table 2).

Neither paper reports curve finding on ImageNet. [[garipov2018loss]] use a pretrained ResNet-50 on ImageNet only for their ensembling procedure, where the top-1 error falls from 23.87% to 23.31% in five epochs (Section 6.1).

## Relation to other ideas

The curves in this page are not straight lines. The curves here are the ones measured by [[garipov2018loss]] and [[draxler2018essentially]]; the settings in which a line segment itself stays at low loss are the subject of [[Linear mode connectivity]].

The geometry has been used for ensembling. [[garipov2018loss]] propose Fast Geometric Ensembling, which starts from a trained network, moves it with short cycles of the learning rate, and ensembles the networks collected in the middle of each cycle, when the learning rate is at its minimum; it improves over Snapshot Ensembles on CIFAR-10 and CIFAR-100 and lowers the ImageNet top-1 error of a ResNet-50 by 0.56 points in five epochs (Sections 5 and 6). The same paper reports that an ensemble of points on a connecting curve matches an ensemble of three independently trained networks (Appendix A.6), which is the result embedded above.

The picture of a minimum as the bottom of a valley of a certain width is what these paths revise. [[draxler2018essentially]] say that minima are not located in finite-width valleys but are connected by paths of nearly constant loss (Section 2), which is a different picture from the one behind arguments that flat minima generalize better. The permutation of hidden units used in the Charlie construction is one of the [[symmetries of the loss landscape]].

## What is not understood

The papers do not characterize the regime in which the phenomenon holds. [[draxler2018essentially]] state that they cannot give a formal characterization, and that a formal proof is complicated by the dependence of the loss on the data distribution (Section 5). [[freeman2016topology]] prove connectivity only for one hidden layer and the oracle risk; their theorem does not cover the deep networks in which the phenomenon was observed, and their path is constructed rather than found by training. The two theorems cited above, from [[baturin2026approximation]] and [[lin2024exploring]], concern shallow networks on the expected risk or the zeros of the population risk, not deep networks trained on finite samples.

Neither paper states a theorem that connects the existence of the paths to the generalization error of a trained network. [[draxler2018essentially]] suggest that the paths imply low Hessian eigenvalues apart from the analytically zero ones, and that minima could be clustered by the height of the barriers between them (Section 6); [[garipov2018loss]] suggest uses in approximate Bayesian inference and in optimization (Section 7). What connectivity implies for the accuracy of a trained network is not settled by either paper.

Open questions include which architectures and training procedures always produce such curves, how the height of the barriers scales with width and depth, and how close the curve that a curve-finding procedure finds is to the minimum energy path. The experiments are on CIFAR-10, CIFAR-100, MNIST and PTB, and neither paper reports curve finding on ImageNet ([[garipov2018loss]], Section 6.1; [[draxler2018essentially]], Section 4).
