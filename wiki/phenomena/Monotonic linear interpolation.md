---
type: phenomenon
summary: Along the straight line from the initial to the final parameters the training loss often decreases monotonically.
home: "[[Phenomena]]"
prerequisites: ["[[Monotonic linear interpolation (definition)]]", "[[Delta-monotonicity]]"]
frameworks: []
models: ["[[Deep linear network]]"]
status: partial
review: draft
---

> [!claim]
> Along a straight line in parameter space from a random initialization to the parameters found by training, the training loss usually decreases without barriers, although large learning rates, adaptive optimizers and batch normalization can make it rise again.

**Monotonic linear interpolation** is the property of a trained network that its training loss is non-increasing at every point of the line segment joining its initial parameters to its final parameters ([[Monotonic linear interpolation (definition)]]). It was introduced as a qualitative probe of the loss landscape by Goodfellow, Vinyals and Saxe, who evaluated the objective at points $\theta_\alpha = (1-\alpha)\theta_0 + \alpha\theta_T$ between initialization and solution and found smooth, approximately convex curves for a range of trained models ([[goodfellow2014qualitatively]]). The observation suggested that successful training does not have to cross barriers between local minima, and it became a reference point for later studies of loss-landscape geometry: Lucas et al. named the property, measured violations, and characterized when it can be expected to hold ([[lucas2021analyzing]]), while Wang et al. showed that even a monotonic curve can contain a long plateau explained by biases, initialization scale and depth rather than by optimization difficulty ([[wang2023plateau]]).

> [!notation]
> - $T$ — the end of training.

## The phenomenon

Goodfellow et al. swept the line from initialization to the end of training for seven models of practical interest and reported that the objective decreases smoothly and monotonically at the resolution of their grid, while noting a shallow barrier near initialization for a convolutional maxout network and a secondary high-error local minimum in the linear interpolation for an MP-DBM that SGD avoided ([[goodfellow2014qualitatively]], Sections 2–4 and Appendix B).

![[Seven trained models decrease smoothly along the initialization-to-solution line]]

Later studies found that the property is widespread but not universal. Lucas et al. measured the smallest loss increase $\Delta$ along the same line ([[Delta-monotonicity]]) over reconstruction and classification experiments, and found that it persisted under most changes of width, depth, activation, initialization and regularization, but failed systematically under large learning rates, adaptive optimizers and batch normalization; they also verified the property qualitatively on a RoBERTa language model ([[lucas2021analyzing]], Sections 4.1 and 4.3).

![[Large learning rates adaptive optimizers and batch normalization can break monotonic linear interpolation]]

The failures are not limited to a particular data set: they appear in deep autoencoders on MNIST, in fully connected classifiers on MNIST and Fashion-MNIST, and in convolutional and residual classifiers on CIFAR-10 and CIFAR-100 ([[lucas2021analyzing]], Section 4.1 and Appendix C).

## The smallest model that shows it

The simplest setting in which the curve appears is the two-parameter factored linear regression of Goodfellow et al.: a depth-two linear model $y = w_1 w_2 x$ trained with squared error to output $1$ at $x = 1$. Its training loss $(1-w_1 w_2)^2$ is non-convex as a function of the two weights, with a saddle point at the origin and a connected manifold $w_2 = 1/w_1$ of global minima. The source evaluates the interpolation analytically rather than numerically, and both its one-dimensional interpolations and its complete two-dimensional loss surface show the same qualitative features as the larger networks: a flattening near the origin along the line from a small random initialization to a solution, a single minimum on that line, and a barrier on the line between two different solutions even though they lie on the same connected manifold ([[goodfellow2014qualitatively]], Section 5 and Figures 9, 10 and 14).

The deep linear model also makes clear what monotonic linear interpolation does not claim: it concerns the line between an initialization and one solution, not the line between two independently trained solutions. Later experiments found no barriers between pairs of initializations or between initialization and optimum pairs, but barriers between pairs of optima ([[lucas2021analyzing]], Section 4.3).

## Explanations

**Small curvature in function space.** Because the loss is convex in the network output, monotonicity follows if the output along the interpolation moves along a straight enough curve towards the target. Lucas et al. formalize this with the [[Gauss length]] of the logit interpolation: a smooth curve in output space ending at the squared-error target with Gauss length below $\pi/2$ has monotonically decreasing loss.

![[A small Gauss length gives a monotone loss along an output-space interpolation]]

The bound is sufficient, not necessary, and applies pointwise to one output trajectory; averaged over a data set, Lucas et al. use the average Gauss length as an indicator. Empirically, both the Gauss length of the logit interpolation and the distance moved in weight space correlate with the size of violations.

![[Weight distance and Gauss length predict failures of monotonic linear interpolation]]

**Lazy training in wide networks.** In the parameter-space picture, if the trained parameters stay close to the initialization, a quadratic expansion of the loss about the converged minimum $\theta^\star$ makes the line decrease monotonically. Lucas et al. prove that this happens with high probability for sufficiently wide fully connected networks trained by gradient descent with a width-scaled learning rate.

![[Sufficiently wide fully connected networks satisfy monotonic linear interpolation]]

This result is restricted to the lazy-training regime of large width and learning rate $\eta_0/m$.

**Plateaus from biases, initialization scale and depth.** A monotonic curve can stay nearly flat for much of the interpolation before descending. Wang et al. attribute this plateau to the interaction between bias terms, small weight initialization and depth: the interpolated weight signal scales as $\alpha^L$ while the output-layer bias scales as $\alpha$, so for small $\alpha$ a bias gap can keep the network predicting a single class and the loss near $\log k$. In a fully connected network with a biased output layer and small initialized weights, they prove both the error and loss plateaus.

![[A small initialization produces a plateau in the loss and error interpolation of a fully connected network]]

They also explain how a bias gap can appear on a balanced data set: in a simplified homogeneous-weight model trained by gradient flow, classes are learned at different times and the bias of the last-learned class becomes the largest. The experimental predictions match the theorem on fully connected networks and VGG networks.

![[Bias initialization scale and depth control the plateau in the interpolation of trained networks]]

In the Wang et al. experiments the plateau changes with bias, initialization scale and depth even though training succeeds in every setting ([[wang2023plateau]], Sections 5 and 6).

## How robust is it?

Monotonic linear interpolation is robust to changes of layer width, depth, activation, initialization method and regularization in the experiments of Lucas et al., and it appears across architectures from fully connected and convolutional classifiers to residual networks and a RoBERTa language model. It is not robust to three training choices:

- **Large learning rates.** In the MNIST and Fashion-MNIST classifier sweep, $71\%$ of SGD configurations with learning rate $1.0$ were non-monotonic, while learning rates at or below $0.03$ always satisfied the property in the reported runs; at $0.1$, $20\%$ of the no-batch-normalization configurations were non-monotonic ([[lucas2021analyzing]], Table 1).
- **Adaptive optimizers.** Adam-trained models on CIFAR-10 and CIFAR-100 violated the property $3.2$ times more often than SGD-trained models; RMSProp and K-FAC showed qualitatively similar behaviour to Adam (Section 4.1.1 and Appendix C.3).
- **Batch normalization.** Batch normalization greatly increased the rate of non-monotonic interpolations on MNIST and Fashion-MNIST classifiers and on ResNet models on CIFAR-10, and the effect was stronger at large learning rates and with Adam (Section 4.1.2 and Table 2).

More generally, the failures are associated with larger weight movement and larger Gauss length, and switching from SGD to Adam midway through training increases both without an immediate spike in training loss ([[lucas2021analyzing]], Section 4.2). The paper suggests the failure is related to the catapult phase, in which a large learning rate carries parameters across a barrier, but it also emphasizes that large learning rates were necessary yet not always sufficient for violations in its experiments (Section 4.1).

The plateau phenomenon is similarly sensitive to choices the source identifies: removing biases shortens the error plateau, homogeneous interpolation of biases shortens it for networks with all or last-layer biases relative to linear interpolation, and smaller initialization and greater depth lengthen it, even though training succeeds in every configuration ([[wang2023plateau]], Section 5). The source notes that plateaus also appear on CIFAR-100 with standard initialization, outside its theorem's small-initialization requirement (Section 6).

## What is not understood

The sources leave several questions open:

- **Limits of the explanations.** Lucas et al. report that their findings on the catapult-phase explanation are inconclusive ([[lucas2021analyzing]], Appendix C.12). The Gauss-length condition is sufficient and the wide-network theorem holds in the lazy-training regime.
- **Relation to optimization and generalization.** Goodfellow et al. say more work is needed to decide whether their smooth paths mean that SGD never encounters obstacles or only that SGD succeeds when obstacles are absent ([[goodfellow2014qualitatively]], Section 1). Lucas et al. report no clear relation between monotonic interpolation and generalization ability across their settings ([[lucas2021analyzing]], Appendix C.1), and Wang et al. conclude that the shape of the interpolation curve need not reflect the hardness of optimization and suggest looking at more complicated structures than linear paths ([[wang2023plateau]], Section 6).
- **Bias dynamics beyond the simplified model.** Wang et al. prove the bias-gap dynamics for a homogeneous-weight network with orthogonal class features, and report that in experiments the ordering of biases does not always exactly follow the order in which classes are learned; they attribute this to correlations between class features and leave the study open ([[wang2023plateau]], Section 6 and Appendix D.5).

There is no interactive figure for this topic yet; the sources report one-dimensional interpolation curves and two-dimensional projections rather than a formula that could be plotted as a figure.
