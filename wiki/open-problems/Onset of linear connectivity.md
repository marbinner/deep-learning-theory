---
type: open-problem
summary: "How early can one predict when two copies of a training run exposed to different minibatches will remain linearly connected?"
home: "[[Open problems]]"
prerequisites: ["[[Linear mode connectivity]]", "[[Early phase of training]]", "[[Error barrier]]"]
status: open
review: draft
---

> [!open]
> How early, without training two copies to convergence, can one predict whether two copies forked from a training run at step $k$ and exposed to different minibatches will end at linearly connected minima, and what early geometric quantity determines the final error barrier?

Fix a network, data set, objective, optimizer and learning-rate schedule. A parent run is trained from initialization $\theta_0$ to some step $k$, and two copies are forked from the same state $\theta_k$ and trained to completion with different samples of SGD noise, that is with different data orders and augmentations. The [[Error barrier|error barrier]] $h(k)$ between the final parameters of the two copies is the instability that [[frankle2020linear]] measures; the network is stable to SGD noise when the barrier is below a small threshold. The **onset of linear connectivity** is the step after which forks of the parent run stay below that threshold, so that the outcome of optimization is determined to a linearly connected minimum.

> [!notation]
> - $h(k)$ — the error barrier between two copies forked from the state of the parent run at step $k$ and trained to completion with independent samples of SGD noise.
> - $\varepsilon$ — the tolerance on the error barrier below which a fork is called stable.
> - $T$ — the total number of training steps of the parent run.

## The question

Let $\theta_k$ be the state after $k$ steps of a parent run of total length $T$ from $\theta_0$. Fork two copies from $\theta_k$, train each to completion with an independent sample of SGD noise, let their final parameters be $\theta_1$ and $\theta_2$, and let $h(k)$ be the error barrier of the straight line segment between them, as in [[Error barrier|Error barrier]]. Call a fork stable at tolerance $\varepsilon$ when $h(k) \le \varepsilon$, and define the onset step $k^\star$ as the smallest $k$ such that $h(k') \le \varepsilon$ for every $k' \ge k$ in the range considered. The question asks for an **early predictor**: a quantity computed from the parent run at or shortly after step $k$ — from its weights, gradients, curvature, activations or the geometry of a single continuation — and a rule using it that predicts whether $h(k) \le \varepsilon$, or predicts the value of $h(k)$ or the step $k^\star$, without training either copy to completion. It also asks how early relative to $T$ such a prediction can be made, and whether it can be made at all.

No cited source states the question as a precise conjecture. [[singh2024landscaping]] state in their future work the closest published question: "Is there an early geometric indicator which can predict the extent of the final barrier?" That asks for a predictor of the barrier, but it does not specify which measurements are allowed, the tolerance, or the cost of computing them. [[frankle2020linear]] define the stability measurement and measure when the barrier falls below 2%, and [[altintas2023disentangling]] report that an early intervention, linear warmup, lowers the final barrier; neither states a conjecture about a predictor available at the fork step. What is missing for a precise statement is a class of allowed early measurements, a decision rule with a stated tolerance, and a requirement that the rule hold uniformly across seeds, architectures, data sets and optimizers.

## What is known

The known results measure the onset by training copies to completion, show how the final barrier moves with the optimizer and how the onset moves with the sparsity of the network, or measure geometric quantities of the final or continuing child networks. [[singh2024landscaping]] leave open whether an early geometric indicator can predict the extent of the final barrier.

### The onset measured from the fork step

[[frankle2020linear]] introduce instability analysis: fork two copies from the same weights, train them to completion with different samples of SGD noise, and measure the [[Error barrier|error barrier]] along the segment between them. At initialization the standard vision networks are not stable except LeNet on MNIST, which is stable; after an early step of training the barrier falls below the stability threshold and stays there. The source measures this onset for networks on MNIST, CIFAR-10 and ImageNet, and reports, for ResNet-20 and VGG-16 on CIFAR-10, that copies forked from a stable step also remain linearly connected throughout their training.

![[Networks trained from different initializations are not linearly connected]]

![[Networks become stable to SGD noise early in training]]

![[After the stability step two copies follow linearly connected trajectories]]

At the extreme sparsities studied, [[frankle2020linear]] find that sparse subnetworks found by [[Iterative magnitude pruning with rewinding|iterative magnitude pruning with rewinding]] become stable earlier than the unpruned networks, and that their stability coincides with matching accuracy. [[frankle2020early]] separately reports that rewinding past iteration 2000 brings essentially no further gain in matching accuracy for ResNet-20 on CIFAR-10, which is close to the stability step that [[frankle2020linear]] measures for the full network.

![[Iterative magnitude pruning subnetworks become stable to SGD noise earlier than the full network]]

![[Iterative magnitude pruning finds matching subnetworks only when they are stable to SGD noise]]

![[Rewinding to 500 iterations suffices for matching subnetworks in ResNet-20]]

### What the early state contains

[[frankle2020early]] measures the state of ResNet-20 during the first 4,000 iterations of training on CIFAR-10 and tests which aspects of the early weights are needed to retain performance. The measurements show that the early phase has a structure of its own, and the perturbations show that neither the signs nor the distribution of the early weights summarize it: replacing the magnitudes at iteration 500 by initialization magnitudes, or shuffling the weights globally or within layers, destroys the benefit of rewinding.

![[Early training of ResNet-20 has three sub-phases]]

![[Signs alone do not preserve a rewound subnetwork in ResNet-20]]

![[Shuffling the early weights of a ResNet-20 subnetwork destroys its performance]]

Whether an early geometric indicator can predict the extent of the final barrier is left open by [[singh2024landscaping]].

### What sets the barrier

[[altintas2023disentangling]] measure the barrier in a controlled ladder of models, from logistic regression to a one-hidden-layer ReLU MLP, and vary the optimizer, learning rate, warmup, architecture and data set one at a time. In the one-hidden-layer model, Adam at a high learning rate breaks the connectivity that SGD with momentum keeps, and linear warmup for 10 epochs reduces the barrier again; the source reads this as suggesting that linear mode connectivity is determined early in training.

![[Connectivity of a one-hidden-layer network depends on the optimizer, the depth and the architecture]]

![[Linear warmup lowers the error barrier of a one-hidden-layer network trained with Adam]]

[[singh2024landscaping]] model the landscape between forked child networks and give a second-order expansion of the barrier in the sibling distance and the endpoint Hessians. The expansion predicts the measured barriers of ResNet-20 on CIFAR-10 in the right ballpark, and the source observes that earlier sibling pairs have a larger angle and their difference plane aligns with the final one sooner. Both the prediction and the sibling geometry are computed from the final child networks, or from their evolution after the fork, rather than from the parent state at the fork step alone.

![[The loss barrier between two forked solutions is second order in their distance]]

![[The second-order barrier prediction matches measured barriers of forked ResNet-20 solutions]]

![[Earlier sibling solutions have a larger angle and a more quickly determined solution plane]]

## What a solution would have to show

As criteria proposed on this page for an answer to the question — not a list stated by any cited source — a solution would name a quantity computable at or shortly after the fork step and a rule that uses it to predict the final barrier or the onset, and would show that the prediction holds.

- **A genuinely early measurement.** The quantity must be computable from the parent run at or before step $k$, or from a single short continuation, without training two copies to completion. The instability analysis of [[frankle2020linear]] trains both copies to $T$ for every fork step it tests; the barrier prediction of [[singh2024landscaping]] uses the Hessians at the final endpoints and the final sibling distance; and iterative magnitude pruning trains the network to completion many times to produce its masks.
- **A predictor, not only an intervention.** The warmup result of [[altintas2023disentangling]] shows that changing the start of training changes the final barrier, and the sparsity result of [[frankle2020linear]] shows that the onset moves with the subnetwork, but neither says which quantity measured at step $k$ predicts the barrier of a fork from $\theta_k$. A solution needs a measurable statistic and a threshold or regression rule, not only a list of factors that matter.
- **A guarantee or a validated predictor.** The rule must either carry a proof in a specified model system, bounding or determining the barrier from quantities at the fork step, or predict the barrier and onset out of sample across seeds, architectures, data sets, optimizers and sparsity levels. The empirical results above each hold in the settings tested: the onset measurements of [[frankle2020linear]] cover vision networks on MNIST, CIFAR-10 and ImageNet, the barrier measurements of [[altintas2023disentangling]] cover its ladder of models, and the expansion of [[singh2024landscaping]] is checked on ResNet-20 and layerwise on ResNet-18, while its sibling geometry is measured on ResNet-20.
- **A stated tolerance and a matching criterion.** The sources use different thresholds: [[frankle2020linear]] calls a network stable when the instability is below 2% and a subnetwork matching when its accuracy drop is below 0.2 percentage points, while [[altintas2023disentangling]] calls a pair linearly mode connected when its barrier is below 2% of error, or 0.02 in its normalization. A prediction of the onset step needs a tolerance, and a prediction of the barrier needs an error bound.
- **Separation from initialization and a description of the transition.** Before the onset the barrier is at its largest, and after it the copies follow linearly connected trajectories; a solution would have to predict where the transition lies, why it moves earlier for sparse subnetworks as [[frankle2020linear]] reports, and why the final barrier is larger for Adam or deeper non-linear networks as [[altintas2023disentangling]] reports. A negative result — a proof that no statistic computable before a certain fraction of training can determine the barrier, or a characterization of the architectures and regimes where none does — would also settle the question in those settings.

## Approaches tried

**Instability analysis and trajectory measurements.** [[frankle2020linear]] proposed the error barrier between two copies trained from a common state with different SGD noise as the measure of whether the final outcome is determined. It went as far as locating the onset for LeNet, ResNet-20, VGG-16, ResNet-50 and Inception-v3, showing that sparse iterative magnitude pruning subnetworks become stable earlier than the unpruned networks, and showing for ResNet-20 and VGG-16 on CIFAR-10 that after the stability step the copies follow linearly connected trajectories. It stopped because the measurement requires training two copies to completion from each fork step, so it certifies stability at a step but does not predict it from the state at that step.

**Rewinding and perturbation of the early state.** [[frankle2020early]] measured the first 4,000 iterations of ResNet-20 on CIFAR-10 and perturbed the weights at rewinding iterations 500 and 2000, testing whether signs, magnitudes, distributions or noise summarize the early state. It went as far as showing that rewinding to iteration 500 suffices for matching subnetworks and that the early state cannot be replaced by signs or by a weight distribution. It stopped at the structure of the early weights: it did not measure the error barrier or propose a statistic that predicts the barrier of a forked pair.

**Controlled interventions in a minimal model.** [[altintas2023disentangling]] isolated a one-hidden-layer ReLU MLP trained with SGD as the smallest model in which linear mode connectivity is robust, and varied the optimizer, learning rate, warmup, architecture and data-set complexity. It went as far as showing that Adam breaks connectivity and that linear warmup substantially lowers the barrier (from 2.86 to 0.23 percentage points on the test set and from 2.92 to 0.17 on the training set at the high learning rate), that weight sharing breaks it while locality does not, and that data-set complexity enlarges the normalized barrier. It stopped at these empirical factors and offered its minimal model as a setting for theory; it did not measure an early geometric indicator or prove why the interventions change the barrier.

**Landscape geometry and barrier expansion.** [[singh2024landscaping]] proposed a mountainside-and-ridge picture of forked solutions and derived a second-order expansion of the barrier in the sibling distance and the curvature at the final endpoints. It went as far as predicting measured barriers of ResNet-20 on CIFAR-10 in the right ballpark and measuring how sibling angles and solution planes depend on the fork epoch. It stopped at quantities of the converged child networks, and explicitly left open whether an early geometric indicator can predict the extent of the final barrier.
