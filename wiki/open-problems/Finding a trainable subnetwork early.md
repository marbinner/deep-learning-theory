---
type: open-problem
summary: "Which measurements during early training identify a sparse mask whose subnetwork, retrained from that checkpoint, matches the dense network?"
home: "[[Open problems]]"
prerequisites: ["[[Lottery ticket hypothesis]]", "[[Early phase of training]]", "[[Pruning at initialization]]"]
status: open
review: draft
---

> [!open]
> Which measurements taken during the early phase of training identify a sparse mask whose subnetwork, retrained from the weights at that point, matches the dense network, without first training the dense network to completion?

Here "warmup" in the question is the early phase of training, not the learning-rate warmup of [[Learning rate schedules and warmup|a learning-rate schedule]]. The object to be found is an [[Early-bird ticket|early-bird ticket]]: a sparse subnetwork drawn at an early step and trained from the weights of that step rather than from initialization, as in a matching subnetwork that has been [[Iterative magnitude pruning with rewinding|rewound]] to an early checkpoint. The practical aim is to avoid the cost of [[Iterative magnitude pruning|training the dense network to completion]] before knowing which weights to keep.

## The question

Fix a training run of a dense network from initialization $\theta_0$ to a final step, and let $i$ be the iteration at which its validation loss is minimal. At an early step $t$ with $t \ll i$, as the source of the question writes, a mask selects a sparse subnetwork whose weights are the surviving entries of $\theta_t$. The subnetwork is then trained in isolation with the mask fixed, and is said to match the dense network when its final accuracy is close to the dense network's.

The question asks for a **measurement** available during the early run — a statistic of the weights, gradients, curvature, activations, or masks at or before step $t$, computed without completing the dense training run — and a rule using it to choose a mask at step $t$ whose subnetwork will match the dense network. An answer would identify both the quantity and the step at which to apply it, and would say in which architectures, data sets and sparsity ranges it works.

None of the sources cited on this page states the question as a precise conjecture. [[you2020drawing]] state an existence hypothesis for early-bird tickets: that there exists a mask such that the subnetwork trained from an early step reaches comparable or better accuracy with $t \ll i$, where $i$ is the iteration at which the dense network reaches its minimum validation loss. That hypothesis says that early-bird tickets exist; it does not state which measurement identifies one. [[frankle2020early]] measures the early state of the network and tests which aspects of it are necessary, but does not propose a single statistic that selects a matching mask. What is missing for a precise statement is a class of allowed measurements, a threshold or decision rule with guarantees, and a matching criterion that holds uniformly across seeds, architectures and datasets. For the paper's hypothesis on the existence of the object, see the definition of an [[Early-bird ticket|early-bird ticket]].

## What is known

### Rewinding and the state of the network

[[frankle2020early]] measures ResNet-20 during its first 4,000 iterations on CIFAR-10, and reports that the statistics of training pass through three sub-phases and that the changes of the first 500 iterations are what later pruning relies on.

![[Early training of ResNet-20 has three sub-phases]]

![[Rewinding to 500 iterations suffices for matching subnetworks in ResNet-20]]

The early state is not captured by its signs or by its weight distribution. Perturbing the weights of an IMP subnetwork at the rewinding iteration shows that signs from iteration 500 paired with initialization magnitudes, and permutations of the weights, fail to preserve the network's performance in ResNet-20, though magnitudes from iteration 500 paired with initialization signs remain substantially better than initialization:

![[Signs alone do not preserve a rewound subnetwork in ResNet-20]]

![[Shuffling the early weights of a ResNet-20 subnetwork destroys its performance]]

The source also reports that the state reached by supervised early training can be approximated by a label-free or blurred-input pre-training phase, although at much larger cost, suggesting that task labels are not necessary to put the network in such a state, though labels accelerate the learning process:

![[Self-supervised rotation or blurred inputs can substitute for the supervised early phase]]

### Stability to SGD noise

A different line uses linear mode connectivity as the early diagnostic. Fork two copies of the network at an early step $k$, train them to completion with different samples of SGD noise, and measure the error barrier along the segment between the two final networks. The step at which the copies become linearly connected is early in each network's own training — after 3% of training for ResNet-20 on CIFAR-10, and after 20% and 16% of training for ResNet-50 and Inception-v3 on ImageNet, on the test set — and at extreme sparsity the subnetworks found by iterative magnitude pruning are matching when they are stable in this sense, with the rewinding points at which they become matching closely coinciding with those at which they become stable:

![[Networks become stable to SGD noise early in training]]

![[Iterative magnitude pruning finds matching subnetworks only when they are stable to SGD noise]]

![[Rewinding to early training finds matching subnetworks at ImageNet scale]]

This identifies a checkpoint (the step at which stability begins) at which IMP subnetworks become stable and matching, and it links stability to matching accuracy across the vision networks studied. Measuring stability at step $k$ trains two copies from $k$ to completion. The mask is generated by IMP, which trains the network to completion, prunes and rewinds; its mask-generation procedure trains the network many times.

### Early-bird tickets and mask distance

[[you2020drawing]] study subnetworks drawn at early epochs and retrained from the weights of that epoch. They report that such early-bird tickets appear as early as epoch 20 of 160 on CIFAR-10 and CIFAR-100 for VGG16 and PreResNet101, and that some match or exceed later tickets and the unpruned network:

![[Early-bird tickets match the dense network when retrained from an early checkpoint]]

To identify an early-bird ticket without knowing the fully trained ticket, the source defines the [[Mask distance between ticket masks|mask distance]] between two structured channel masks and selects an epoch when the last five consecutive distances are below a threshold:

![[Mask distance identifies early-bird tickets]]

The same scheme does not match the unpruned network at moderate pruning on ImageNet:

![[Early-bird training falls below the unpruned network on ImageNet at moderate pruning]]

The mask distance is a low-cost statistic computed from masks available at each early epoch. Its evidence is confined to structured channel masks from batch-normalization scaling factors, CIFAR-10 and CIFAR-100 for the main claim and ImageNet ResNet18/ResNet50 for the larger-data test, with a default threshold of 0.1 on the normalized distance.

## What a solution would have to show

A solution would state a measurement and a decision rule that together name a mask at an early step $t$, and show that the masked subnetwork trained from $\theta_t$ matches the dense network. It would have to make the following precise, since the results above leave each of them open.

- **A cost that is genuinely early.** The measurement must be computable at or soon after step $t$, without training the dense network to completion or retraining candidate masks to completion. The error-barrier test of [[frankle2020linear]] does not meet this cost requirement, because it trains two copies from step $k$ to completion, even though the step it identifies is early.
- **A selection rule, not only a checkpoint.** It must identify which mask to draw, or how many weights to keep, at step $t$. Knowing that rewinding to iteration 500 or 2000 succeeds leaves open which mask and sparsity will match the dense network.
- **A guarantee or a validated predictor.** The rule needs to predict matching accuracy across seeds and across architectures, datasets and sparsity ratios, or carry a bound on the loss relative to the dense network. The empirical results above each hold in the settings tested; none gives an out-of-sample guarantee, and on ImageNet at 30% pruning all compared methods, including early-bird training, fall below the unpruned network for ResNet18 and ResNet50.
- **A matching criterion.** "Match" needs a stated tolerance on accuracy or validation loss: [[frankle2020linear]] counts a rewinding iteration as one where a subnetwork is matching only where a majority of its nine samples are matching at an accuracy drop below $0.2\%$, while [[you2020drawing]] gives no numeric tolerance.
- **A separation from initialization.** The rule has to be distinguished from a mask found at initialization, and the question has a negative side too: a proof that no statistic computable before much of training can predict the mask, or a characterization of the architectures and regimes where none exists, would also answer it for those settings.

## Approaches tried

**Rewinding and perturbing the early state.** [[frankle2020early]] used iterative magnitude pruning with rewinding to measure which iterations of ResNet-20 on CIFAR-10 support matching subnetworks, finding saturation by iteration 2000, and perturbed the state at iterations 500 and 2000 to test whether signs, distributions or noise summarize it. The approach reached the conclusion that the early state matters and is not recoverable from these summaries, and it also showed that label-free or blurred pre-training can approximate the early state. [[frankle2020early]] reports that the weights at the rewinding point are highly non-independent and cannot easily be approximated, making approaches that attempt to jump directly to the rewinding point unlikely to succeed (Section 7).

**Early-bird tickets and mask distance.** [[you2020drawing]] searched for channel-pruned subnetworks at early epochs and proposed the [[Mask distance between ticket masks|mask distance]] between consecutive structured masks as the signal that the connectivity has settled, selecting the epoch when five consecutive distances fall below a threshold. It went as far as matching or exceeding the dense network on CIFAR-10 and CIFAR-100 with VGG16 and PreResNet101, and testing ImageNet with ResNet18 and ResNet50. The source uses a threshold of 0.1 on the normalized mask distance; on ImageNet at 30% pruning early-bird training is below the unpruned network for ResNet18 and ResNet50, and the paper leaves the choice of pruning ratio as future work.

**Stability to SGD noise and linear mode connectivity.** [[frankle2020linear]] proposed the error barrier between copies trained from an early checkpoint as a measure of whether the final outcome is determined, and found that the step at which networks become stable is early and closely coincides with the rewinding point at which IMP subnetworks become matching. It went as far as measuring the stability of IMP subnetworks at rewinding points for ResNet-20, VGG-16, ResNet-50 and Inception-v3 at one extreme sparsity each, and — for ResNet-20 and VGG-16 across sparsities — finding that the points at which they become matching closely coincide with those at which they become stable. The diagnostic trains two copies from step $k$ to completion and evaluates a pruning mask produced by IMP, whose mask-generation procedure trains the network many times.

**Pruning at initialization.** An alternative to waiting for warmup is to choose the mask before any training. On the networks tested, masks found at initialization by magnitude, SNIP, GraSP or SynFlow fall below magnitude pruning after training, and their masks are insensitive to shuffling within layers or redrawing the kept weights:

![[Pruning at initialization falls below magnitude pruning after training]]

![[Masks found at initialization are insensitive to shuffling and reinitialization]]

This approach went as far as eliminating the dense training run, but it did not find a mask that matches the dense network at non-trivial sparsity on ResNet-20 or ResNet-50; the source reports that the useful information its masks extract is the layerwise proportions by which to prune the network, not which individual weights to remove.

**Signs of the initialization.** For small MNIST and CIFAR-10 networks, keeping the signs of the initial weights when reinitializing a winning ticket improves retraining over reinitializing without them, and the source concludes that the sign of the initial weights is the important part of the initialization:

![[Only the signs of the initial weights are needed for a winning ticket]]

This approach went as far as showing that a coarse property of the initialization can preserve the advantage of a winning ticket in small networks, but the later perturbation experiments on ResNet-20 found that signs from the rewinding iteration are not sufficient for deeper networks when paired with other magnitudes.

**Pre-training without labels or with blurred inputs.** [[frankle2020early]] tested whether a different objective can put the network in the state that the supervised early phase reaches, and found that rotation prediction or 4× blurred inputs can do so while random labels do not. It went as far as replacing the supervised early phase in ResNet-20 on CIFAR-10, but needed about 32 times as many epochs for rotation; the combined blur-and-rotation pre-training failed on ResNet-20 while working on VGG-13.
