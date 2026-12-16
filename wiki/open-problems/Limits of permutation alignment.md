---
type: open-problem
summary: "Which differences between learned features force a loss barrier after the best permutation of hidden units in a residual network?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Take two independently trained residual networks of the same width that both solve their task, and take the [[Permutation alignment of two networks|permutation alignment]] of the second that makes their [[Loss barrier along a linear path|loss barrier]] as small as any alignment can. Which differences between the features the two networks learned — and how measured — force that best barrier to stay positive, as a function of the width, the architecture and the task?

## The question

No source states this question as a conjecture, so the page states none of its own. What the sources do supply are the pieces one by one. The conjecture that permutation alignment is enough for the solutions SGD reaches is stated for feedforward networks, [[Most SGD solutions are linearly mode connected modulo permutation]], and says nothing about which feature differences could defeat it. The observation that drives the question is [[ainsworth2023git]]'s: relatively thin models do not seem to obey linear mode connectivity after matching, "yet still exhibit similarities in training dynamics. This suggests that either our permutation selection methods are failing to find satisfactory permutations on thinner models or that some form of invariance other than permutation symmetries must be at play in the thin model regime" (Section 5.3) — the paper names no feature difference that would force a barrier, and offers only the two alternatives. What is missing for a precise statement is a measure of the difference between the learned features that is invariant to the relabelling and to the other redundancy of the parameterization — without it "different features" cannot be quantified, and "the best permutation" is not a quantity any source computes: [[ainsworth2023git]] note that a failure to find a permutation cannot rule out the existence of a good one, and that with the astronomical number of permutation symmetries the conjecture is essentially impossible to disprove for a realistically wide model (Section 5).

The question names a residual network because that is where the barrier was measured without reaching zero. On [[ImageNet]] the ResNet-50 models of [[ainsworth2023git]] fall short of zero barrier after matching, by 67% relative to naive interpolation (Section 5.1), while on [[MNIST]] and on wide ResNet-20 models on [[CIFAR-10]] the same procedure reaches zero. [[jordan2023repair]] then measures that the barrier between *aligned* deep networks stays large for standard ResNets on [[CIFAR-10]] and [[ImageNet]], and traces it to variance collapse of the interpolated network — the variance of its activations decaying with depth — which neuron alignment alone does not repair. A precise answer to the question would have to say whether these barriers are a failure of the alignment or a property of the pair, and what about the pair forces it.

## What is known

What is known divides into four strands: the positive result and its conjecture, the counterexamples that bound what the conjecture can say, the measured feature differences between independently trained networks, and the barriers that survive the best alignment.

**The positive result, and the conjecture it supports.** The alignment procedure is activation or weight matching, and after it the barrier is often zero:

![[Permutation matching gives zero-barrier linear mode connectivity between independently trained networks]]

The conjecture that this is the rule for SGD solutions is [[Most SGD solutions are linearly mode connected modulo permutation]], and three theorems support it. At random initialization the analogous statement is proved for wide one-hidden-layer ReLU networks, with a rate that depends on the input dimension:

![[Wide one-hidden-layer ReLU networks are linearly mode connected at initialization modulo permutation]]

For trained networks it is proved in the mean-field regime, for a bounded Lipschitz activation that excludes ReLU:

![[Two wide two-layer networks trained by SGD in the mean-field regime are linearly mode connected modulo permutation]]

And in a teacher-student model, under an assumption about the distribution of the minima themselves, the barrier after a chosen permutation falls to zero at rate $m^{-1/2}$ in the width:

![[The loss barrier modulo permutation between two-layer ReLU teacher-student minima falls to zero at rate m to the minus one half]]

All four say the barrier can be made small by a permutation; none says when it cannot be, or which feature difference would keep it large.

**The counterexamples: a barrier can be forced.** Two constructions show that the property is not a consequence of the architecture alone. The first builds two networks that fit a task perfectly and that no permutation connects:

![[A pair of perfectly fitting networks can fail to be linearly mode connected modulo permutation]]

The second shows the failure is already present in the simplest family of parameterizations of one function: a one-hidden-layer ReLU function has a continuum of width-two factorizations indexed by a mixing angle, and the only permutation of the two units exchanges the ends of the family, so interpolation between matched models generically leaves the set of parameterizations of the function:

![[A one-hidden-layer ReLU function has a continuum of width-two factorizations that no permutation matches]]

Neither construction is presented as a network SGD reaches. [[ainsworth2023git]] reads its counterexample as suggesting that the connectivity of SGD solutions may be thanks to the bias of the optimizer rather than to the landscape alone: the existence of adversarial basins suggests that finding linear mode connectivity between independently trained models is thanks to inherent biases in optimization methods (Section 4). [[lin2026spectral]] reads its width-two continuum differently — as a reason that one-to-one neuron relabelling is too rigid, motivating alignment maps that need not be bijections (Section 3). For this page they are the existence half of the answer: a positive barrier after the best alignment is possible, and it is forced in the first by the order in which the two hidden layers test their inputs — one tests $x_2 > 0$ before $x_1 < 0$, the other the reverse — and in the second by the redundancy of the parameterization.

**The feature differences that exist.** Independently trained networks of the same architecture do not have the same units. Among four AlexNet-derived networks trained on [[ImageNet]], some units have a near-perfect counterpart in another network and others have no counterpart above a correlation of $0.5$, and the fraction with no counterpart rises from 17% in the first convolutional layer to 92% in the fourth:

![[Some features are relearned across initializations and others are not]]

The agreement has a shape in width: the centered kernel alignment between two independently trained convolutional networks grows with the layer width toward $1$, and the early layers saturate first:

![[Wider networks learn more similar representations across initializations]]

These measurements say that the units of two runs differ, and that the difference shrinks with width. What they do not say is whether the unmatched units are what the barrier measures. No source in the wiki measures the feature difference and the barrier on one pair of networks.

**The barriers that survive the best alignment.** After alignment the barrier is not always zero even at the width the measurements use, and the sources give three mechanisms. First, thin models: the barrier of [[ainsworth2023git]] does not fall to zero for $1\times$-width VGG-16 and ResNet-20 on [[CIFAR-10]], which the paper reads as either a failure of the matching or the presence of another invariance. Second, the tasks: when the two models are trained on disjoint tasks, permuting one to the other and averaging leaves the merged model far below an ensemble, because a one-to-one permutation inherently assumes that most features across the two models are correlated, and the features of models trained on different tasks are not:

![[Permutation-based merging fails between networks trained on disjoint tasks]]

Third, the depth of the interpolation: for standard deep networks the barrier between two aligned networks stays large, and [[jordan2023repair]] traces it to variance collapse — the variance of the activations of the interpolated network decays with depth — which rescaling the preactivations repairs:

![[Permutation alignment alone leaves a variance barrier in deep interpolated networks, which rescaling the activations repairs]]

Two further facts set the scale of what a limit can be. Widening alone, with no permutation and with a calibrated softmax, connects independently trained MLP, VGG-11 and ResNet-20 models by weight averaging:

![[Widening independently trained networks connects them by weight averaging without any permutation]]

And beyond permutations, correspondences that are not bijections can align what permutations cannot: on asymmetric networks of different widths whose permutation symmetries are explicitly broken, the spectral re-basin of [[lin2026spectral]] reaches the lowest midpoint barriers among the compared methods on [[CIFAR-10]] and [[ogbn-arXiv]] and stays competitive on [[MNIST]], and its bound converts the layerwise alignment residual into a barrier bound through the curvature along the segment:

![[The loss barrier of a linear path between two networks is at most an eighth of the curvature bound times the sum of the squared layerwise deviations]]

![[Spectral re-basin lowers the loss barrier of asymmetric networks of different widths below matching and transport baselines]]

## What a solution would have to show

A solution would answer the question in two parts, and neither is in the literature the page cites.

- **A measure of the difference.** A quantity of a pair of trained networks that says how different their learned features are, invariant to the permutation of the hidden units and to the other redundancy of the parameterization — the continuum of [[A one-hidden-layer ReLU function has a continuum of width-two factorizations that no permutation matches]] shows that no coordinate-level measure can be it. The existing measurements are candidates of the wrong kind: the correlation of units of [[Some features are relearned across initializations and others are not]] is read in the coordinate system of the units, and the centered kernel alignment of [[Wider networks learn more similar representations across initializations]] is invariant to a permutation but collapses a layer comparison to one number and is not tied to any barrier.
- **The link to the barrier.** A theorem or a controlled measurement tying that quantity to the barrier after the best permutation: for which values of the quantity is the best barrier forced positive, and at what width. The closest existing result is the bound of [[lin2026spectral]], which says a small alignment residual and a curvature bound along the segment make the barrier small; it bounds the barrier of a given alignment from above, and says nothing about the best one. The theorems of the mean-field and teacher-student settings show the barrier can be made small when the two runs are close in the right sense, and their proofs match the neurons of one run to the neurons of the other one-to-one — a permutation, in the mean-field case — so they do not reach the case the question asks about, where no such matching is available.

What the results above leave out of it: every theorem is about widths above a threshold, an activation that excludes ReLU, or an assumption about the minima themselves; every measurement of a surviving barrier is at one architecture family at a time, and none measures the feature difference and the barrier together. The question as the hub states it — a residual network — is answered by no theorem at all: the mean-field theorem excludes ReLU, the teacher-student theorem is about an MLP, and the counterexamples are about two-hidden-layer networks that no source says SGD reaches.

## Approaches tried

- **Alignment search** ([[ainsworth2023git]]). Activation matching as a linear assignment problem on the activations, weight matching as a sum of bilinear assignment problems solved by coordinate descent over the layers, and a straight-through estimator that learns the permutation. It reaches zero barrier on [[MNIST]] and on wide ResNet-20 on [[CIFAR-10]], and lowers the [[ImageNet]] barrier by 67%; its limit is the one the question grows from: thin models did not appear to show linear mode connectivity after matching, which the paper says may be a failure of the matching or may require an invariance other than permutation symmetry (Section 5.3). The search itself cannot certify a permutation: none of the three methods proves its permutation is the best, and the paper notes that a failure to find one cannot rule out a good one existing (Section 5).
- **Relaxing the permutation** ([[singh2020model]], [[lin2026spectral]]). Optimal transport matches units fractionally and allows models of different widths to be fused, outperforming vanilla averaging and approaching an ensemble's accuracy after finetuning ([[singh2020model]], Section 5.3); the spectral re-basin of [[lin2026spectral]] matches layers through the spectral geometry of neuron graphs, with maps that need not be square or bijective, and reaches the lowest barriers among the compared alignment methods on [[CIFAR-10]] and [[ogbn-arXiv]]. Both go where permutations cannot — different widths, explicitly broken symmetries. The spectral bound converts the residual into a barrier bound: it is an upper bound on the barrier of the alignment it is computed for, and not a statement about the best one. Theorem 3.1 of [[tatro2020optimizing]] bounds the loss of the aligned interpolating network from above by the loss of the unaligned one, but it bounds a loss at the interpolation, not the barrier along the segment.
- **Repairing the interpolated network** ([[jordan2023repair]]). When the aligned interpolation still has a barrier in deep networks, the source traces it to variance collapse of the interpolated network and rescales its preactivations to match the endpoint statistics, removing 60-100% of the barrier. It moved the setting out of strictly permuted interpolation, as the source itself says, and left the hardest case — ResNet50 on [[ImageNet]] — with a barrier of 20.1% after the repair.
- **Changing the path** ([[tatro2020optimizing]], [[draxler2018essentially]]). Where the straight line is not enough, align the units first and then fit a curve: the aligned curve beats the unaligned one on [[CIFAR-10]] and [[CIFAR-100]], and minimum energy paths between trained minima of deep networks have almost no barrier at all. Both leave the linear path of the question intact: they answer that a path exists, not what forces a barrier on the straight line after the best permutation.
- **Widening instead of aligning** ([[ito2025really]]). Simply widening two independently trained models, with a calibrated softmax, connects them by weight averaging with no permutation, which the source explains by layerwise exponentially weighted connectivity. The source reports the barrier only after calibration and leaves larger models to future work.
- **The counterexamples** ([[ainsworth2023git]], [[lin2026spectral]]). Two hand-built pairs of networks that fit their task and that no permutation connects, and the continuum of width-two factorizations of one function that no permutation matches. They show the question has a positive answer in principle — a barrier can be forced — and neither is presented as a solution SGD reaches, so they say nothing about which feature differences the runs of a training process actually produce.