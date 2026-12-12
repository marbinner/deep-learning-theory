---
type: concept
summary: Averaging the parameter vectors along a training trajectory into one model, the proved noise reduction for least squares and the flatter, more accurate solutions observed in deep networks.
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Linear regression]]"]
frameworks: []
models: ["[[Linear regression]]"]
architectures: ["[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Averaging the parameter vectors that a training run visits gives one model in place of the run: for least squares the average lowers, as one over their number, the noise that a constant step size leaves in the iterates, and in the convolutional networks where it was measured it is more accurate than the endpoint of training, in a flatter region of the training loss.

**Weight averaging** is the replacement of a single parameter vector by the average of several. The vectors are those that [[Stochastic gradient descent|stochastic gradient descent]] visits along one trajectory, so the average is taken in the space of parameters rather than in the space of predictions, and it costs one extra copy of the parameters. The practice has a proved part and an observed part, in very different settings. For least squares the average of the iterates of constant-step descent is an estimator whose excess risk is bounded and whose fluctuations fall with the number of averaged iterates, a result in the line of work on averaging in stochastic approximation. For deep networks the same average, taken under a cyclical or constant learning rate, raises test accuracy in the experiments of [[izmailov2018averaging]], who call it [[Stochastic weight averaging (definition)|stochastic weight averaging]], and the paper explains the gain by the flatness of the region around the average rather than by a theorem about the network. Its cyclical rate falls linearly from a maximum to a minimum over each cycle and jumps back to the maximum at the end of it, without the rising phase of the triangular policy; the paper proposes it as discontinuous and unlike the cyclical schedules it cites, for which exploration matters more than the accuracy of individual proposals (Section 3.1).

The distinction matters for how far the page's claims reach. The bound for least squares is proved for a convex quadratic risk; the gain in the networks is an observation, and its explanation is a picture of the loss surface. Neither says that averaging the parameters of networks trained from different initializations gives a working model.

## Intuition

A training run with a constant or cyclical learning rate does not stop at a point: it keeps moving, and the parameters at the end of each cycle differ from those at the end of the next. The fluctuations are the noise of the gradient estimates. Under the simplifying assumptions that the paper borrows from the sampling picture of constant-step descent, the iterates are approximately a draw from a distribution concentrated around the region of low loss, and averaging the visited parameters divides that noise down, while the part of the motion that carries the parameters towards the region is common to all the iterates and survives the average; this is the sampling picture that Section 2 of [[izmailov2018averaging]] borrows from the literature on constant-step descent.

In a region where the loss is low, the average is also in a different place within the region from the endpoint. The endpoint of conventional training with a decaying learning rate is, in the experiments of [[izmailov2018averaging]], near the boundary of the region, while the average of the points visited by moving around the region lies nearer its middle. The paper reports that the surfaces of training loss and test error are shifted with respect to each other, and it reads the central point as the one that the shifted surface of the test error favours (Sections 3.1 and 3.6).

## The smallest model that shows it

The smallest setting is [[Linear regression]]: a linear predictor fitted by the [[Squared loss|squared loss]], with one example per step of stochastic gradient descent and a constant learning rate. There the population risk is a quadratic in the parameters, and the excess risk of an average of iterates has an explicit bound, which is Theorem 1 of [[jain2017markov]]. The bound has two terms. The first is the distance of the initialization from the optimum, contracted by a fixed factor at every step; it is the bias, and it vanishes as the run goes on. The second is the noise of the gradient estimates; the average of $T-t$ of them has a variance term of order one over $T-t$, so the excess-risk bound falls as one over the number of averaged iterates, though the fluctuation the bound displays — the square root of that term — is of order one over their square root.

That is the mechanism in its simplest form: a constant step size leaves a noise floor that does not fall with more steps, and averaging the iterates is what removes it. The result is stated in the next section with its conditions.

## Formal statement

The first result is the one just described. It holds for any distribution of the inputs whose second moment matrix is invertible and whose fourth moment is finite, and from any initialization; the labels need not be a linear function of the inputs plus independent noise, and the bound pays for that through the misspecification factor. The average is taken over a tail of the trajectory, so the first, transient iterates need not be kept.

![[Averaging the iterates of stochastic gradient descent bounds the excess risk for least squares]]

The second result explains why an average of weights can stand in for an ensemble of the networks without building the ensemble. The average of the predictions of nearby networks and the prediction of their averaged weights differ only at second order in the distance of the networks from their average, while the predictions of two of the networks differ at first order. The argument is a Taylor expansion of one scalar prediction in the parameters, and it holds for every model whose prediction is twice differentiable in its parameters.

![[Averaging the weights of nearby networks approximates averaging their predictions]]

## Evidence and limits

The evidence from deep networks is the pair of findings of [[izmailov2018averaging]] that follow. The first is the accuracy itself: on CIFAR-10, CIFAR-100 and ImageNet, with the convolutional networks that the paper tries, the averaged weights are more accurate than the endpoint of conventional training, and the gain costs almost no computation because the average is updated at most once per epoch.

![[Stochastic weight averaging raises the test accuracy of convolutional networks]]

The second is the comparison of the loss surfaces, which is the paper's evidence for the word *wider* in its title. Along random directions from the two solutions of the ResNet-164, and along the line between the two solutions of the ResNet-164 and of the VGG-16, the loss and the error rise more slowly around the averaged solution, so it lies in a flatter region of the training loss than the endpoint. At the two solutions themselves the training losses are similar and the error of the endpoint is $1.5\%$ lower on the ResNet-164; the paper notes that the training loss of the averaged solution is slightly higher and that it is not a local optimum.

![[Stochastic weight averaging finds a flatter solution than conventional training]]

The limits are those of the two settings. The bound for least squares needs the risk to be a convex quadratic and the step size to be constant and below a threshold; the theory of Polyak and Juditsky that [[izmailov2018averaging]] invokes is a theory for convex problems, and the paper itself says that there are in general no convergence guarantees for a non-convex loss (Section 3.6). In the networks the gain is observed, not proved, and the explanation by flatness is a comparison along particular directions rather than a measurement of the curvature.

Three further limits are in the paper and in the setting. The average is not a minimum of the training objective: its training loss is often slightly higher than that of the endpoint, which the paper takes as a sign that it is not a local optimum (Section 1). It is an average of points from one trajectory, in the same basin of attraction as the endpoint (Section 1), and the paper does not average networks trained from different initializations. And an exponentially decaying running average of the weights under a decaying learning rate, which smooths the trajectory, performs comparably to conventional training in the paper's experiments rather than better (Section 4): the gain is tied to the equally weighted average under a learning rate that keeps the run moving.

## Relation to other ideas

Weight averaging is the parameter-space counterpart of [[Deep ensembles]], which averages the predictions of independently trained networks. The Taylor expansion above says that the two agree to second order when the networks are close in parameter space, and the paper uses it to suggest that the average of a trajectory can approximate an ensemble at the cost of one model.

The paper's stated reason for averaging the weights is that the proposals of Fast Geometric Ensembling lie on the periphery of the most desirable solutions, so their average lies nearer the middle; it explains the gain by the [[Flat minima|flatness of minima]], the hypothesis that solutions in broad regions generalize better, which it attributes to earlier work (Sections 1 and 3.4). [[Sharpness-aware minimization]] pursues the same property by changing the objective rather than the parameters: it penalizes a high loss in a neighbourhood of the parameters during training. Averaging weights leaves the objective alone: it changes which point of the trajectory is kept, and for a [[Batch normalization (definition)|batch-normalized]] network the mean and standard deviation of the average's activations are recomputed in one further pass over the data. [[Early stopping]] also chooses a point on the trajectory, by stopping the run instead of averaging it.

Within training dynamics, the same idea appears whenever an optimizer keeps a running average of its iterates rather than the last one; in the exponentially decaying running average under a decaying learning rate that [[izmailov2018averaging]] measures, it smooths the trajectory without performing better than conventional training. The analysis above is the case in which that average is the estimator; in a network the average is a model whose accuracy the paper measures, and the paper presents the flatness comparison as its explanation of the gain, not as a proof (Section 3.4).