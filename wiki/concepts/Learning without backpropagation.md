---
type: concept
summary: "Asymmetric feedback, forward gradients and local learning rules: what each computes in place of a backward pass, and how far each scales."
home: "[[Optimization]]"
prerequisites: ["[[Backpropagation (definition)]]"]
frameworks: []
models: ["[[Deep linear network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Feedback alignment, forward gradients and the Forward-Forward algorithm replace backpropagation's backward pass by random feedback, directional derivatives or local goodness objectives, and each approaches backpropagation on small benchmarks while scaling to larger problems remains unresolved.

**Learning without backpropagation** names several families of training rules that compute parameter updates without a backward pass in which each layer's error signal is multiplied by the transpose of its forward weight matrix. Backpropagation computes the gradient exactly and cheaply, but it requires that transpose and a sequential backward sweep, which is implausible for biological synapses and awkward for pipelined or memory-limited hardware. The approaches here differ in what they put in place of that sweep: [[Feedback alignment]] uses a fixed random feedback matrix ([[lillicrap2014random]]; [[nokland2016direct]]), forward-gradient methods estimate the gradient from a directional derivative along a random perturbation and can use activity perturbations and local losses to control variance ([[baydin2022gradients]]; [[ren2023scaling]]), and the [[Forward-Forward algorithm]] replaces the backward pass by two forward passes with a local goodness objective ([[hinton2022forward]]). The source of [[bartunov2018assessing]] compares the first family on ImageNet and shows that the small-benchmark successes did not yet carry over unchanged to large-scale image classification.

## Intuition

**Replace the transpose by a fixed random matrix.** Backpropagation sends the output error to a hidden layer through the transpose of the forward weight matrix, so that every synapse would need to know the weight of its reciprocal connection. Feedback alignment keeps a fixed random matrix for that feedback path and lets training adapt the forward weights instead.

![[Feedback alignment]]

The source of [[lillicrap2014random]] reports that the angle between the feedback-alignment update and the backpropagation update starts near a right angle and shrinks during training: the forward weights change until the fixed random matrix acts like the transpose the backward pass would have used. Direct feedback alignment removes the chain of feedback matrices altogether: every hidden layer receives the output error through its own fixed random matrix.

![[Direct feedback alignment]]

**Estimate the gradient from forward evaluations.** A different route avoids backward weights entirely: compute the directional derivative of the objective along a random direction in one forward-mode pass, and use that scalar to form a noisy estimate of the gradient. This is the forward gradient of [[baydin2022gradients]].

![[Forward gradient]]

Because the estimate keeps only the component along one random direction, its variance can be large when the parameter space is high-dimensional. Two modifications reduce the variance. Perturbing the activities of a layer rather than all weights keeps the perturbation dimension equal to the number of postsynaptic units, not the number of weights ([[ren2023scaling]]).

![[Activity-perturbed forward gradient]]

Dividing the network into modules with their own local losses and stopping gradients between modules further reduces the number of parameters each estimate updates ([[ren2023scaling]]).

![[Local greedy forward gradient]]

**Replace the backward pass by two forward passes.** The Forward-Forward algorithm keeps the forward computation only: a positive pass on real data and a negative pass on corrupted data adjust each layer locally to raise or lower a goodness measure, with layer normalization passing only the relative activity to the next layer ([[hinton2022forward]]).

![[Forward-Forward algorithm]]

## The smallest model that shows it

The clearest exact setting is a one-hidden-layer linear network trained by feedback alignment on a linear target. The source of [[lillicrap2014random]] proves that, with standard normal inputs, a feedback matrix whose columns are independent, and forward weights initialized at zero, the error matrix under the continuous-time limit of the algorithm converges to zero. This is the smallest model in which a fixed random feedback path is proved to transmit enough information to train a hidden layer.

![[Feedback alignment drives the error of a linear network to zero]]

The proof is a Lyapunov argument, not a property of stochastic gradient descent at a finite learning rate or of nonlinear networks. The source states the theorem precisely to isolate the feedback mechanism: the hidden weights need useful modifications, and a random feedback matrix can supply them. The same mechanism is what the larger experiments below test, but the theorem establishes it only in the linear idealized setting.

## Formal statement

The empirical result that introduced feedback alignment on a standard benchmark compares it with backpropagation on a small fully connected network for MNIST.

![[Feedback alignment matches backpropagation on MNIST]]

The source of [[nokland2016direct]] extends the comparison to direct feedback alignment and to deeper fully connected networks on MNIST and CIFAR-10, and reports that direct feedback alignment can train much deeper networks than feedback alignment under the same simple initialization.

![[Direct feedback alignment matches backpropagation on fully connected MNIST and CIFAR networks]]

The difference between those small-network results and the large-scale behavior is the subject of the ImageNet evaluation of [[bartunov2018assessing]].

![[Feedback alignment and direct feedback alignment do not scale to ImageNet]]

For forward-gradient methods the basic theoretical fact is that the directional estimate is unbiased for any differentiable objective ([[baydin2022gradients]]).

![[The forward gradient is an unbiased gradient estimator]]

Its practical difficulty is variance, which the source of [[ren2023scaling]] decomposes and compares across the two perturbation schemes.

![[Gradient estimation variance]]

![[Activity perturbation has lower variance than weight perturbation for the forward gradient]]

Combining activity perturbations with local greedy losses is the design that [[ren2023scaling]] tests on image classification, and [[baydin2022gradients]] also measures whether a forward-gradient step is cheaper than a backpropagation step.

![[Local greedy forward gradient matches backpropagation on MNIST and CIFAR-10 but not on ImageNet]]

![[The forward gradient is cheaper than backpropagation per optimization step]]

The Forward-Forward algorithm is evaluated in small networks on MNIST and CIFAR-10 by its source ([[hinton2022forward]]).

![[The Forward-Forward algorithm reaches near-backpropagation accuracy on MNIST and CIFAR-10 in small networks]]

## Evidence and limits

The evidence splits into three kinds. First, there are exact results for idealized settings: the linear convergence theorem of [[lillicrap2014random]] and the unbiasedness theorem of [[baydin2022gradients]], together with the variance formulas of [[ren2023scaling]]. These establish mechanisms, not convergence of full nonlinear training: the linear theorem is continuous-time and the unbiasedness theorem says nothing about the variance or the number of steps needed.

Second, there are empirical comparisons on small benchmarks. Feedback alignment and direct feedback alignment approach backpropagation on fully connected MNIST and CIFAR-10 networks ([[lillicrap2014random]]; [[nokland2016direct]]), local greedy forward gradient approaches it on MNIST and CIFAR-10, and Forward-Forward reaches comparable test error on small MNIST networks and only slightly worse error on CIFAR-10 in the local-receptive-field networks tried by [[hinton2022forward]]. These results are measured on the specific architectures, optimizers and preprocessing of each source; [[bartunov2018assessing]] notes that its architecture search was guided by target propagation and that its direct feedback alignment results are a rough approximation of attainable performance.

Third, there are the larger-scale limits. On ImageNet, [[bartunov2018assessing]] reports large errors for feedback alignment and memory infeasibility for direct feedback alignment, while [[ren2023scaling]] narrows but does not close the ImageNet gap for local greedy forward gradient. The snippet that [[hinton2022forward]] investigates stays in networks of a few million connections and leaves scaling open. The forward-gradient runtime advantage of [[baydin2022gradients]] is measured on MNIST models, and the source reports that the advantage narrows as depth grows. Thus the wiki currently has no figure for the subject and no result that a backpropagation-free rule matches backpropagation on large-scale tasks.

## Relation to other ideas

All of these procedures are alternatives or approximations to [[Backpropagation (definition)]], and in their empirical comparisons they are trained by variants of [[Stochastic gradient descent (definition)]] or adaptive optimizers. Feedback alignment is closely tied to the question of weight symmetry in the backward pass, and its linear theorem is a statement about the [[Deep linear network]] model. Forward-gradient methods connect to directional derivatives and automatic differentiation, while the local greedy variant is a form of layerwise or modulewise learning with stop-gradient boundaries. The Forward-Forward algorithm is a contrastive layer-local procedure: its positive and negative passes play a role analogous to a contrastive objective, but the goodness is defined inside each hidden layer rather than by a single global loss.

The open questions are concrete: how to retain the variance reduction of local losses while closing the ImageNet gap; whether feedback alignment or its variants can be made to scale with better architectures and hyperparameter tuning, as the source of [[bartunov2018assessing]] suggests; and whether the small-network results of [[hinton2022forward]] extend to the larger architectures that motivated backpropagation in the first place. The wiki records no theorem that any of these procedures converges on a nonlinear deep network, and the empirical results above should be read as evidence for the mechanisms and their present limits, not as a settled replacement for backpropagation.
