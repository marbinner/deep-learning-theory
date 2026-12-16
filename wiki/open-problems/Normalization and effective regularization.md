---
type: open-problem
summary: "Can a learning rate schedule reproduce the effect of weight decay on the learned features of a partially normalized network?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> In a network whose outputs are invariant to a positive rescaling of some of its weight vectors — a partially normalized network — does there exist a learning-rate schedule $\eta_t$, together with no weight decay, that reproduces the learned features that the same network learns with weight decay $\lambda$ at a constant learning rate?

## The question

No source states this question as a single conjecture, so the page states no conjecture of its own, and no conjecture note is embedded here. The pieces that do exist are of two kinds. One kind says what weight decay does to a scale-invariant layer: it sets the layer's effective learning rate, drives the layer's weight norm to an equilibrium, and balances the gradient-to-weight ratios of the normalized layers of the network. The other kind says that the balance weight decay sets is a moving target under a learning-rate schedule, rising as the schedule drives the rate to zero, and that scaling the decay by the schedule holds it constant. What is missing for a precise statement is a definition of *reproducing the learned features* — a measurable on the trained weights or on the function the network computes, and a class of partially normalized networks and of training tasks over which the reproduction is claimed. Nothing in the sources connects a schedule to the features a partially normalized network ends up with; the nearest statements say what a schedule does to the norm dynamics and what the decay does to the balance of the layers' rates of learning, in settings where the decay is kept.

## What is known

The results below each answer a piece of the question in one setting, and the page's tables sort them by setting and by how they are known.

**What weight decay does to one scale-invariant layer.** Van Laarhoven's identity is the root: on a weight whose output is invariant to its scaling, one step with decay is one step on the normalized weight with a larger learning rate,

![[Weight decay raises the effective learning rate of a scale-invariant layer]]

proved for one step and one layer. Over a run the norm settles where the shrink from the decay balances the growth from the gradient noise,

![[Weight norm converges to its equilibrium under SGD with weight decay]]

proved under assumptions on the moments of the unit gradient. Defazio reads the same balance as a steady state of the gradient-to-weight ratio,

![[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]]

a heuristic derivation that the source supports by experiment, and Kosson et al. measure the equilibrium the noise-dominated theory predicts for the angular update of the layer,

![[Weight decay sets the angular update of the scale-invariant layers of a network at a common rotational equilibrium]]

on ResNet-50 trained on ImageNet with SGD with momentum and on a weight-standardized GPT-2 trained on OpenWebText with AdamW. The page reads the three descriptions — the effective learning rate, the equilibrium norm, the rotational equilibrium — as one balance seen in three measures; no source states this, and the nearest the sources come to it is [[defazio2025]] reading Kosson et al.'s work as considering effective learning rates as the size of the angular update and showing that weight decay induces a balancing effect, together with Kosson et al.'s own reading of the balanced average rotation as "a proxy for the effective learning rate".

**What weight decay does to the whole network.** Under a constant rate the gradient-to-weight ratios of all the normalized layers converge to the same value,

![[Weight decay balances the gradient-to-weight ratios of all the normalized layers of a network]]

which [[defazio2025]] calls layer balancing and reads as the reason one global learning rate can serve every layer. The per-step law behind the balance is exact,

![[The effective step size of a scale-invariant block obeys an exact recurrence in which the schedule and the norm growth compete]]

proved for any schedule and any loss that is scale invariant in the block: a schedule factor and the geometric self-quenching of the norm growth compete at every step, and the schedule enters only through that factor. On a solved normalized linear regression model with isotropic inputs the constant-schedule version of the same dynamics has no stable interior equilibrium,

![[On a normalized linear regression model a constant schedule with weight decay has no stable equilibrium and recurs instead]]

so the same paper proves that the balance point of its two-dimensional map is an unstable spiral source that the dynamics leave; the page reads this as the balance the decay sets in the gradient-to-weight ratio being a point the dynamics leave in that model, which no source states. The same paper reports that a decaying schedule pushes the system into the contraction-dominated regime and suppresses the instability there.

**What a schedule does to the balance.** With a schedule the steady state of the gradient-to-weight ratio becomes a moving target that rises as the rate falls, the end-of-training rise of the gradient norm that [[defazio2025]] calls tail blow-up, and scaling the decay of the normalized layers by the rate over its maximum holds the target constant,

![[Scaling the weight decay with the learning-rate schedule holds the gradient-to-weight ratio of a normalized layer constant]]

a heuristic steady state that the source validates on a 200B-token run of a 120M-parameter language model and on ImageNet training of a ResNet-50 model. The correction keeps the decay: it rescales it along the schedule, and it says nothing about what a schedule alone, with no decay at all, would do to the features of a partially normalized network.

**What weight decay does to the learned function.** Two empirical results bear on the other half of the question. In batch-normalized convolutional networks on CIFAR-100, most of the generalization benefit of weight decay came from the normalized layers, whose function the decay cannot constrain, and the benefit was almost entirely reproduced without any decay by rescaling the weights after every epoch to the norms the decayed network had, and fully closed by also adding weight decay to the top layer,

![[Weight decay in a batch-normalized network acts through the effective learning rate]]

so the effect travelled through the effective learning rate and not through the penalty on the function. And in a 124M-parameter GPT-2 trained on OpenWebText in bfloat16 at learning rate 0.001, every run without weight decay diverged late in training while runs with it trained stably; the source also reports that reducing the learning rate to 0.0006 prevents the divergence even without decay, at the cost of slower training, and reads the higher learning rate with weight decay as the better remedy,

![[Weight decay prevents late-training divergence in low-precision language model training]]

so weight decay has an effect that the source reads as not fully carried by the effective learning rate: it is necessary in practice to prevent loss divergence and remains necessary for stable bfloat16 training. Neither result compares a schedule with the decay; both are about the decay against nothing, which is the page's reading of the two papers, each of which says nothing about the other.

## What a solution would have to show

A solution would be, over a named class of partially normalized networks and training tasks, one of two things. A positive answer: a learning-rate schedule $\eta_t$, stated as a formula of the network and of the training task, with no weight decay, such that the trained weights or the computed function of the scheduled run match, up to a stated measure and a stated error, those of the same network trained with weight decay $\lambda$ at a constant rate — together with a statement of what the schedule has to know about the network for the match to hold. A negative answer: a proof, on a named partially normalized network and task, that no schedule reproduces the decayed run's learned features under the same measure, or a measured separation between the two runs that no schedule of the tested family closes. What the results above leave out of both is exactly the comparison: every result above either keeps the decay and moves the schedule ([[Scaling the weight decay with the learning-rate schedule holds the gradient-to-weight ratio of a normalized layer constant]], [[The effective step size of a scale-invariant block obeys an exact recurrence in which the schedule and the norm growth compete]]), or keeps the schedule constant and moves the decay ([[Weight decay balances the gradient-to-weight ratios of all the normalized layers of a network]], [[Weight norm converges to its equilibrium under SGD with weight decay]]), or measures the decay against no training rule at all ([[Weight decay in a batch-normalized network acts through the effective learning rate]], [[Weight decay prevents late-training divergence in low-precision language model training]]). The recurrence result of [[On a normalized linear regression model a constant schedule with weight decay has no stable equilibrium and recurs instead]] is the one result that speaks to a schedule replacing the decay — it shows the balance point the decay would set is unstable under a constant schedule on a solved model — but it is proved on a normalized linear regression, not on a partially normalized network, and it leaves the features unmeasured. A measurable of the learned features is missing everywhere: no source above compares the features of a scheduled run with those of a decayed run.

## Approaches tried

[[zhang2019three]] replaced the decay of a batch-normalized network by per-epoch rescaling to the decayed network's norms and recovered most of the generalization benefit; it went as far as showing the effect travelled through the effective learning rate of the normalized layers, and stopped at a transfer experiment on CIFAR-100 that reproduces one decayed run rather than predicting a schedule from the network. [[defazio2025]] derived the steady state of the gradient-to-weight ratio under a constant rate and the tail blow-up under a schedule, and corrected the decay by scaling it with the schedule; it went as far as holding the steady state constant along the schedule and removing most of the end-of-training rise of the gradient norm, and stopped at a correction that keeps the decay — the question of a schedule without decay is not addressed, and the paper itself leaves the remaining drift of the gradient norm open. [[amin2026schedule]] derived an exact per-step law in which the schedule enters through one scalar factor, and proved that on a solved normalized linear model the constant-schedule balance is an unstable spiral source that a decaying schedule suppresses; it went as far as a proved mechanism by which a schedule changes the balance, and stopped at the solved model — the source's Interpretation claims that the recurrent dynamics observed in trained normalized networks arise from this discrete-time geometry, but the instability itself is proved only on the solved isotropic model, and the source's Limitations do not extend the proof to anisotropic covariance or general deep networks. [[kosson2024rotational]] measured the rotational equilibrium of the layers under weight decay and built rotational optimizer variants that hold the layers at their equilibrium by construction; it went as far as separating the equilibrium from the transient and showing the schedule then controls the angular update directly, and stopped at a constant learning rate — its measurements are of the decay at work, not of a schedule replacing it.