---
type: phenomenon
summary: Two networks trained from one initialization with different SGD noise are joined by a straight line of low loss, once training has passed an early step; from different initializations they are not.
home:
  - "[[Optimization]]"
  - "[[Phenomena]]"
prerequisites: ["[[Loss landscape]]", "[[Stochastic gradient descent (definition)]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Two copies of one network, trained from the same initialization to completion with different samples of SGD noise, are joined by a straight line segment along which the error stays near the endpoints' error, once training has passed an early step; from independent initializations the same segment rises to random guessing.

**Linear mode connectivity** is the observation that the randomness of mini-batch training does not scatter a network's outcome over the loss landscape: after an early step of training, the minima that different samples of SGD noise lead to are linearly connected, the straight line between them staying at low error. [[frankle2020linear]] reported it in 2020 with a procedure it calls instability analysis, and showed that before that step, early in training, the same straight line is a path of high error. It sets linear mode connectivity apart from the curved connectivity of independently initialized networks, which [[garipov2018loss]] and [[draxler2018essentially]] report: their minima are connected by curves of low loss but not by straight lines ([[frankle2020linear]]), while the minima reached from one initialization are.

The measure is the [[Error barrier|error barrier]] $h$: the largest error along the segment between the two networks, above the mean of their endpoint errors. The property is defined next.

![[Linear mode connectivity (definition)]]

## The phenomenon

[[frankle2020linear]] measure the barrier by a procedure they call instability analysis: train two copies of the same network from the same initialization with different samples of SGD noise, meaning different data orders and augmentations, and interpolate the two results. They call a network stable to SGD noise when the two copies are linearly mode connected, and take a network stable when the error does not increase along the path, that is when the instability is zero; they repeat the measurement from the state of the network at each step $k$ of training.

At initialization the straight line fails everywhere it was measured. For the standard vision networks of the paper, ResNet-20 and VGG-16 on CIFAR-10 and ResNet-50 and Inception-v3 on ImageNet, the train and test error along the segment between the minima of two copies rise to random guessing; only LeNet on MNIST, trained with Adam, is an exception, and its error rises by less than a percentage point.

![[Networks trained from different initializations are not linearly connected]]

After an early step of training the same measurement gives the opposite answer. Forking the two copies at step $k$ and training each to completion with different SGD noise, the barrier falls as $k$ grows and the network becomes stable early in training: at iteration 2000 for ResNet-20 and VGG-16, 3% into training, and at about epoch 18 for ResNet-50, 20% into training, on ImageNet. From the stable step on, the outcome of optimization is determined to a linearly connected minimum: whatever the sample of SGD noise, the final copies are joined by a segment of low error.

![[Networks become stable to SGD noise early in training]]

Two further measurements show how large the connected minima are. The distance between the two final copies decreases linearly as $k$ grows, but the source finds no clear relationship between that distance and the instability, and no critical distance threshold crossed when the networks become stable (Appendix B of the source). And for ResNet-20 and VGG-16, two copies forked from a stable step stay linearly connected at every epoch of their training: after iteration 2000 the two follow identical optimization trajectories modulo linear interpolation (the main text of the source).

The second source varies the setting rather than the step. [[altintas2023disentangling]] repeat the same measurement, two runs from the same random initialization differing only in their sample of SGD noise, on a ladder of models from logistic regression up, trained for 200 epochs with the cross-entropy loss. Logistic regression is linearly mode connected for every data set, batch size and optimizer tried, as a convex problem should be; linear networks of 2, 4 and 8 layers stay very connected under SGD with momentum, while Adam breaks the connectivity, and at a high learning rate the barrier of the 4-layer linear network reaches 47.74 percentage points of test error. Turning the activation non-linear at larger depth enlarges the barrier even for SGD, while an MLP with one hidden layer and ReLU activation stays connected under SGD, with a test barrier of 0.05 percentage points at a high learning rate and 0.02 with warmup.

![[Connectivity of a one-hidden-layer network depends on the optimizer, the depth and the architecture]]

The same paper reports what breaks the connectivity of that one-hidden-layer model: Adam at a high learning rate, a barrier of 2.86 percentage points that linear warmup for 10 epochs brings back to 0.23; a convolution or a single attention layer, which tie weights, while a locally connected layer, which does not, stays connected — the attention model's connectivity decays, and is restored at a lower learning rate of 0.001; and, with the barrier normalized by the endpoint accuracy, increasing data-set complexity from MNIST to TinyImageNet.

A third setting connects solutions of different tasks rather than two runs of one task. [[mirzadeh2020linear]] study continual learning on rotated MNIST and split CIFAR-100: the multitask solution, found by continuing from the solution $\hat\theta^\star_1$ of task 1 and training on both tasks together, is joined to the continual minima $\hat\theta^\star_1$ and $\hat\theta_2$ by a line segment of low validation loss, while the loss along the segment between $\hat\theta^\star_1$ and the continual minima rises. The connectivity breaks when the multitask solution is trained from a different initialization instead of from $\hat\theta^\star_1$, and when the structure shared between the tasks is destroyed by input noise, label corruption or removal of classes, in a two-task MNIST→[[Fashion-MNIST]] setup.

![[A multitask solution is linearly connected to the continual solution it continues]]

## The smallest model that shows it

The phenomenon is empirical, and the smallest model in which it is observed robustly is the one [[altintas2023disentangling]] isolate: an MLP with one hidden layer and ReLU activation, trained with SGD with momentum on MNIST, whose two runs from the same initialization differ only in their sample of SGD noise. On it the barrier is 0.05 percentage points of test error at a high learning rate and 0.02 with linear warmup, and every intervention the paper tries moves it from there: the optimizer, the depth of the activation's non-linearity, weight sharing, and the complexity of the data set. The paper adopts this model "given its strong connectivity values and non-trivial nature", and says its results can serve as a guide for theoretical progress, equipping the theorist with a model that is simple but rich in phenomenology.

Connectivity is at its weakest at initialization: none of the networks except LeNet on MNIST — trained with Adam — is stable there, and the error along the segment between the minima of two copies rises to random guessing. Within the ladder of [[altintas2023disentangling]], the failure appears as soon as the optimizer changes: Adam raises the barrier of the 2-layer linear network by about a percentage point (1.30 against 0.01 for SGD at a high learning rate), and breaks the connectivity of the 4-layer and deeper linear networks and of the one-hidden-layer ReLU MLP at a high learning rate, while SGD with momentum keeps it. The one-dimensional toy landscape of [[singh2024landscaping]] shows how a barrier arises at all: two minima at $-1$ and $1$, each with a quadratic approximation, are jointly modeled by the product of the two quadratics, whose loss has a bump between the minima; a hierarchy of such barriers, the paper suggests, is what a landscape of many minima looks like.

For the barrier between two final networks that forked from a common point, [[singh2024landscaping]] prove an expansion that separates the two contributions: the distance between the networks and the curvature along it.

![[The loss barrier between two forked solutions is second order in their distance]]

The proposition is an expansion with an explicit cubic remainder, not a bound, and the paper checks its predictions against measured barriers for ResNet-20 on CIFAR-10, finding them in the right ballpark. It says that the barrier grows with the distance between the two networks, measured through the geometry of the convex combination of the two Hessians at the endpoints, and that when the dominant eigenvectors of the two Hessians are aligned the barrier is maximized at the midpoint of the segment, as is often seen in practice.

[[lin2026spectral]] prove the bound that the expansion suggests: if the Hessian of the loss has an operator norm at most $\beta$ along the straight path between two parameter vectors, the barrier is at most $\beta/8$ times the sum of the squared deviations of the layers, and the proof bounds it by $\beta/8$ times the squared distance between them.

![[The loss barrier of a linear path between two networks is at most an eighth of the curvature bound times the sum of the squared layerwise deviations]]

The source notes that the condition is a curvature bound on the loss along the segment itself, a generic smoothness result of endpoint distance, and that the barrier is controlled by the layerwise quantities its objective minimises; the paper's experiments measure the barriers its method reaches.

## Explanations

The sources offer three explanations, each tied to the measurements that support it, and none is a theorem about trained networks.

**The fork happens on a ridge or on a slope.** [[singh2024landscaping]] propose a mountainside-and-ridge picture, and support it with the geometry of the forked runs on ResNet-20. When the siblings are forked from the initialization, a wide ridge separates them throughout their training; forked a few epochs in, they are separated by a lower ridge that extends to convergence; forked much later, they are separated by essentially a bump. The angle between the siblings, measured from the initialization or from the fork point, is larger for earlier forks, and the plane of their difference is determined more quickly for earlier forks, as the picture predicts: an early fork puts the two runs on different sides of the landscape, a late fork only separates them along one slope. The picture explains why the barrier of [[frankle2020linear]] falls as the fork step grows, and why the barrier at initialization is at its largest, but it is presented as a hypothesis and a metaphor, and its barrier expansion has been checked on one architecture.

**The updates move in directions of low curvature.** [[mirzadeh2020linear]] argue that while the multitask loss is minimized, the updates from $\hat\theta^\star_1$ to the multitask solution move in directions of low curvature of the first task's loss, so the loss of task 1 stays low along the segment; for a smooth loss, low loss along a direction forces low curvature along it. They support the argument by measuring the top 50 eigenvectors of the Hessian at the first-task minimum on rotated MNIST: the direction to the continual solution lies among the top eigenvectors, while the direction to the multitask solution is nearly orthogonal to all of them, hence spanned by low-curvature eigenvectors. The same measurement shows that moving in low-curvature directions is necessary but not sufficient: with longer training both directions leave the low-curvature subspace, the continual solution then suffers a considerable increase in the loss of task 1 while the multitask solution does not, so higher-order terms matter for the continual one.

**The optimizer and the architecture decide.** [[altintas2023disentangling]] attribute Adam's barriers to its adaptivity, and find that across all settings it considers Adam tends to amplify the barriers; linear warmup, which keeps the early updates small, reduces the barrier again, suggesting that connectivity is determined early in training. On the architecture side, the paper's controlled comparison inside the one-hidden-layer model — a locally connected layer and a convolution obtained from one weight matrix by sparsity and weight tying — finds that weight sharing, not locality, is what breaks the connectivity, and suggests it plays a larger role than previously appreciated. The paper does not prove why weight sharing or Adam break the connectivity; its results are offered as a guide for future theoretical work on linear mode connectivity.

What would tell these apart: the ridge picture predicts a barrier that a geometric indicator measured during training could foretell, which [[singh2024landscaping]] leaves as an open question; the curvature explanation predicts that the direction to the continual solution lies in the subspace of high-curvature eigenvectors and the direction to the multitask solution in the low-curvature one, which it has checked by cosine overlaps with the top 50 Hessian eigenvectors on one benchmark; and the optimizer explanation predicts that a change that damps the early updates helps — [[altintas2023disentangling]] reports that warmup lowers the barrier Adam raises, and that gradient clipping preserves linear mode connectivity, without naming a mechanism.

## How robust is it?

The observation holds across the settings its sources report, with qualifications that matter.

- **The fork step.** Connectivity at the end of training holds once the fork is past an early step, and the step is early: 1.5% to 20% of training across the networks of [[frankle2020linear]]. Before it, the barrier is at its largest. The step is not a property of the network alone: the subnetworks of iterative magnitude pruning become stable earlier than the full network — for ResNet-20 at iteration 500 rather than 2000 (Appendix B of the source).
- **The initialization.** Shared initialization is what the sources' setting has in common. [[frankle2020linear]] find that independently initialized vision networks are not linearly connected, and [[mirzadeh2020linear]] find that on split CIFAR-100 the connectivity between the continual and the multitask solution breaks when the multitask solution starts from a different initialization, while on MNIST it survives. Connectivity from different initializations is the subject of [[Mode connectivity]], which finds curved paths.
- **The optimizer.** Under SGD with momentum the barrier stays low on MNIST at every depth, and grows as the data set becomes more complex, with the 2-layer runs at the high learning rate unstable on CIFAR-10, CIFAR-100 and TinyImageNet ([[altintas2023disentangling]]). Adam breaks the connectivity at high learning rates and warmup reduces the barrier again ([[altintas2023disentangling]]). Varying the batch size, turning off momentum, adding weight decay or a cosine schedule does not change the behaviour in the preliminary experiments of [[altintas2023disentangling]], and gradient clipping preserves connectivity.
- **The architecture.** Depth with a non-linear activation enlarges the barrier; one hidden layer is robust. Weight sharing — a convolution, a single attention layer — breaks it, locality does not ([[altintas2023disentangling]]). The instability analysis of [[frankle2020linear]] covers LeNet, ResNets, VGG and Inception-v3; the barrier measurements of [[altintas2023disentangling]] cover linear networks, MLPs of one to eight layers, a single attention layer (the one-block ViT-like model of Appendix D) and a convolution obtained by weight tying.
- **The data set.** With the barrier normalized by the endpoint accuracy, the more complex the data set the larger the barrier, from MNIST to TinyImageNet ([[altintas2023disentangling]]). In continual learning, destroying the structure shared between the tasks — input noise, label corruption, removal of classes — breaks the connectivity ([[mirzadeh2020linear]]).
- **The threshold.** The sources' criteria differ. [[frankle2020linear]] takes a network stable when the error does not increase along the path, that is when the instability is zero, and measures the barrier at 30 evenly spaced interpolation points. [[altintas2023disentangling]] takes a barrier below 2% for a model to be linearly mode connected, and evaluates the barrier at 11 points. A barrier near zero is what the first source takes for connected; a negative one says the segment is lower than its own endpoints, which neither reports for the trained networks.

The barrier is not a statement that the two networks are close. After stability, the distance between the two final copies of ResNet-20 is more than half the distance the network travels in all of training, and any network on the segment reaches full test accuracy (Appendix B of [[frankle2020linear]]).

## What is not understood

- **Why the barrier falls when it does.** No source derives the step at which a network becomes stable from properties of the architecture, the data or the optimizer. [[frankle2020linear]] measures it; [[altintas2023disentangling]] suggests from the warmup result that connectivity is determined early in training; [[singh2024landscaping]] leaves "is there an early geometric indicator which can predict the extent of the final barrier?" open.
- **Why weight sharing and Adam break it.** [[altintas2023disentangling]] reports both effects and attributes Adam's to adaptivity, but offers no mechanism or proof, and names its one-hidden-layer model as a setting for theory that would explain them.
- **The regime.** The expansion of [[singh2024landscaping]] is second order in the distance between the two networks with a cubic remainder; whether the higher-order terms matter for the barriers of trained networks is open, and its predictions are checked on CIFAR-10 only.
- **What connectivity implies.** None of the sources connects the existence of the low-loss segments to the generalization of the trained networks. [[frankle2020linear]] uses stability to explain when pruned subnetworks reach full accuracy, and [[mirzadeh2020linear]] builds an algorithm on it, but neither says what linear mode connectivity says about the solution found.

The permutation-aligned variant of linear mode connectivity, in which two independently trained networks are first matched by a permutation of their units before interpolation, is a separate line of work that this page does not cover; [[singh2024landscaping]] cites it as related (Entezari et al.; Ainsworth et al.), and the curvature of the loss and its spectrum are the subject of [[Hessian spectrum]]. [[lin2026spectral]] extend that line beyond permutations: they align the layers through the spectral geometry of neuron graphs, prove that the alignment residual controls the barrier through the bound above, and report that on asymmetric networks of different widths whose permutation symmetries are broken the activation-based variant reaches the lowest midpoint test loss barriers on CIFAR-10 and ogbn-arXiv. The earliest report of linear mode connectivity that [[frankle2020linear]] names is by Nagarajan and Kolter, cited there as (2019) and listed there under its paper on uniform convergence, who train MLPs from the same initialization on disjoint subsets of MNIST and find linear paths of constant test error between them; the source's own reference does not match the description.

## See also

- [[Mode connectivity]], for the curved paths between independently trained networks.
- [[Lottery ticket hypothesis]], for the use of stability to SGD noise in iterative magnitude pruning ([[frankle2020linear]]).
- [[Edge of stability]], for the regime of gradient descent in which the sharpness hovers at its threshold.
- [[Hessian spectrum]], for the curvature that the barrier expansion of [[singh2024landscaping]] is built from.