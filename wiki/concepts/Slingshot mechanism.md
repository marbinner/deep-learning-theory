---
type: concept
summary: "Late in training, an adaptive optimizer and no explicit regularization leave the last-layer weight norm cycling between growth and plateaus, and grokking happens at the onset of those cycles."
home: "[[Training dynamics]]"
prerequisites: ["[[Adam]]", "[[Grokking]]"]
frameworks: []
models: ["[[Modular arithmetic tasks]]"]
explains: ["[[Grokking]]"]
status: contested
review: draft
---

> [!claim]
> In a classification network trained with Adam or AdamW, cross-entropy and no explicit regularization, the norm of the last layer's weights alternates late in training between phases of rapid growth and plateaus, each transition marked by a spike in the training loss; the source calls a full cycle a slingshot, reports that grokking almost always happens at the onset of these cycles and is absent when they are suppressed, and reports no cycles at all with stochastic gradient descent.

**The slingshot mechanism** is what [[thilak2022slingshot]] found while looking for the cause of [[Grokking]]: not a property of the task or the architecture but an anomaly of the optimizer, in the terminal phase of training, when the training error is already zero and training continues. It matters for two reasons. It is one of the accounts of [[Grokking]] in the wiki, and the one that looks for the cause in the optimizer rather than in the objective; and the source says its findings contradict the assumptions of the convergence theory of adaptive optimizers — that theory typically assumes $L$-smooth cost functions, bounded stochastic gradients in the $L_2$ or $L_\infty$ norm, decreasing step sizes and stable convergence — and casts doubt on the ability of current theories to explain the mechanism. What the source proves about it is nothing: the cycles are an observation, the account of why they happen is a hypothesis with one quadratic example behind it, and the source says it lacks a theoretical explanation and removed its attempts at a rigorous definition. Later work ([[liu2026glitching]]) proves that under cross-entropy loss the largest Hessian eigenvalue tends to zero at interpolation when the predicted probabilities converge to the one-hot labels and the derivatives are locally bounded, reports that computing the loss in double precision removes late slingshot spikes, and proves exponential growth of the global classifier and feature means under approximate neural collapse and Softmax Collapse. The mechanism is reported for classification networks trained with adaptive optimizers on algorithmic tables, on subsets of CIFAR-10 and on synthetic data; the source reports no cycles with Adagrad and none with stochastic gradient descent, with or without momentum.

## Intuition

Two things happen in sequence. The cross-entropy loss on a training set that is already fitted pushes the norm of the classification layer up: the loss keeps falling as the logits grow, and the direction of the layer turns towards the maximum-margin classifier far more slowly than its norm grows. That is the picture the source takes from [[soudry2018implicit]] and its extension to adaptive optimizers, and it is what its measurement of the last-layer norm starts from.

What the source then observes is that the growth does not go on. The norm rises until a phase transition, at which the training loss spikes, the norm stops growing and stays at a plateau for a while, and the features of the earlier layers — which barely moved during the growth — change rapidly. Then the norm grows again, and the cycle repeats. The source's hypothesis is that the term the adaptive update adds to its denominator is what stops it: the constant $\xi$ sets the curvature a run can tolerate, so a run that reaches no low-curvature region is flung to another region of parameter space while the small gradient directions are amplified. [[The adaptive denominator makes the last-layer norm growth stall at high curvature]] states the hypothesis and the one example behind it, in the notation of that example rather than this wiki's.

The cycle is a sequence of two phases with different things moving in them, and the second is the one the source reads as feature learning: the classification layer grows while the representation is still, and the representation moves while the classification layer is held.

## The smallest model that shows it

The source offers no model in which the cycles can be computed. The smallest setting in which the whole picture is measured is its main experiment: a decoder-only transformer of two layers, width 128 and four attention heads, about 450,000 trainable parameters, trained on division modulo a prime with a random fraction of the equations, by [[Adam]] at learning rate 0.001, weight decay zero, $\beta_1 = 0.9$, $\beta_2 = 0.98$ and the denominator constant $\xi = 10^{-8}$ of [[Adam]], and minibatches of 512. This is the setup of [[power2022grokking]], and the source uses it to show what happens after the training accuracy reaches one, which that paper does not look at: training accuracy is high around step 300, validation accuracy only after $10^5$ steps, and in between the last-layer norm cycles.

What the measurement adds is the separation of the two phases. The relative change of the features of each layer is small during a phase of norm growth and large at the transition to a plateau, so the representation is not what is growing; and the training loss is low during the growth and fluctuates during the plateau.

The nearest thing to a calculation is the source's quadratic example, and it is small in a way that matters: it is one quadratic cost in the variables of the example, not a network. Its update subtracts a step whose size is divided by the size of the gradient plus the constant $\xi$, and the source works out the condition under which the error from that cost's minimiser contracts: the spectral norm of the cost's matrix must lie below twice the constant divided by the step size, a stricter requirement than the one gradient descent needs when $\xi<1$, since gradient descent's bound is instead twice the reciprocal of the step size. So a smaller $\xi$ demands a lower-curvature region. The example says that the constant sets the curvature a run tolerates; it says nothing about what a network's norm does, and the source draws no further conclusion from it than the hypothesis above.

## Formal statement

The cycle itself, and where it was seen:

![[The last-layer weight norm of a classification network cycles under an adaptive optimizer]]

Its relation to generalization, the finding the paper reports alongside the mechanism:

![[Grokking at the onset of slingshots]]

The curvature measurement that the source reads as evidence for its hypothesis:

![[The curvature along the update direction peaks at the transition to a norm plateau]]

And the hypothesis itself, which is a conjecture and not a result:

![[The adaptive denominator makes the last-layer norm growth stall at high curvature]]

The four statements share one setting: a classification network, the [[Cross-entropy loss|cross-entropy loss]], [[No explicit regularization|no explicit regularization]], and an adaptive optimizer — [[Adam]], [[AdamW]] or RMSProp. They differ in what each adds: the first observes the cycles and where, the second ties them to grokking and to the constant $\xi$ the source varies, the third measures the curvature, and the fourth is the hypothesis about both. Of these, only the second names the phenomenon it is about, [[Grokking]]; the article's own claim is that the cycles and grokking have one cause, and the source does not test that.

None of the four is a derivation, and none of them says why a plateau in the norm helps generalization; what the source reports is that the two happen together, that raising the constant breaks them together, and that the cycles are absent when the optimizer is SGD. Later results bearing on the conjecture are shown in the next section.

## Later work bearing on the conjecture

[[liu2026glitching]] proves Theorem A.1: for a classification task with cross-entropy loss, if the model converges to an interpolation solution, meaning its predicted probability vector converges to the one-hot label, and the derivatives of the network are locally bounded, then the largest eigenvalue of the Hessian converges to zero. The paper concludes that the optimization then operates far below the stability threshold $2/\eta$ during the late training phase and that the instability does not arise from the curvature of the loss landscape.

![[The largest Hessian eigenvalue vanishes at interpolation under cross-entropy loss]]

The same paper, [[liu2026glitching]], reports that casting the loss computation to float64 removes the late slingshot spikes while early edge-of-stability oscillations persist in a narrow network trained in double precision, which it reads as evidence that the late spikes are a numerical artifact rather than a curvature-driven optimizer instability.

![[Slingshot spikes disappear in double precision while early edge-of-stability oscillations remain]]

The paper [[liu2026glitching]] also proves Theorem 3.7 under additional assumptions: for a ReLU network with cross-entropy loss on class-balanced batches, under the geometric assumptions of Proposition 3.6 and if the rate of change of the residual probability mass is negligible compared with the rate of change of the global weight norm, Softmax Collapse makes the norms of the global weight mean and global feature mean grow exponentially, with the weight mean becoming anti-parallel to the feature mean. The geometric assumptions are that the model satisfies NC1, NC2 and NC3′, and that the global weight mean is orthogonal to the classification subspace; the proof of Theorem 3.4 also assumes mean reduction for the loss (Appendix C.1.5).

![[Numerical Feature Inflation makes the global classifier and feature means grow exponentially under Softmax Collapse]]

[[prieto2025grokking]] studies Softmax Collapse in float32 cross-entropy training without weight decay and shows that it stops generalization, while double precision delays it and a stable softmax loss avoids it. The paper states that slingshots are a different instability, leaves open whether and how Softmax Collapse causes them, and reports in its appendix that a large Adam denominator constant can stop learning before collapse by dominating the second moment.

![[Softmax Collapse stops grokking in float32 cross-entropy training without weight decay]]

[[acharya2026grokking]] models AdamW through a heuristic spectral gating condition in which the stability ceiling grows with the square root of the second moment and the denominator constant. Its experiments train a multilayer perceptron on modular addition with full-batch AdamW and weight decay 0.1, and measure that the generalizing solution is over 700 times sharper than the initial stability threshold set by the constant; it interprets slingshots as variance injection that lifts that ceiling. The setting has weight decay and does not report its loss, the spectral condition is heuristic, and the measurement is of the generalizing basin rather than last-layer norm cycles.

![[The generalizing solution of modular addition is 721 times sharper than AdamW's initial stability threshold]]

## Evidence and limits

- **What is observed.** The cycles and the coincidence with grokking are observations of one paper, on the architectures and datasets its experiments cover: two-layer transformers on eighteen algorithmic datasets of [[power2022grokking]], vision transformers on subsets of [[CIFAR-10]] from 10,000 to 50,000 samples and on the full training set, a VGG11-like convolutional network with and without batch normalization, a six-layer fully connected network and a six-layer deep linear network on 200 samples, and a four-layer fully connected network on synthetic data. The source reports several cycles per run and no cycles with Adagrad, with [[Stochastic gradient descent (definition)|SGD]] or with SGD with momentum.
- **What the source proves.** Nothing in the source is a theorem about the cycles. The source says it lacks a satisfactory theoretical explanation and removed its attempts at a rigorous mathematical definition, and it says the mechanism does not follow from any known optimization theory it is aware of. The hypothesis is stated with the word "hypothesize", and the quadratic example behind it is a contraction condition on one example.
- **Later work.** [[liu2026glitching]] proves that the largest Hessian eigenvalue tends to zero at cross-entropy interpolation under locally bounded derivatives, and reports that computing the loss in float64 removes the late slingshot spikes while early edge-of-stability oscillations remain. It also proves exponential growth of the global classifier and feature means under approximate neural collapse and Softmax Collapse. [[prieto2025grokking]] shows that Softmax Collapse stops grokking without weight decay and leaves its causal relation to slingshots open; [[acharya2026grokking]] gives a heuristic variance-gated stability account and measures a sharp generalizing basin with weight decay.
- **The optimizer, and what the source does not vary.** The cycles are reported with Adam, AdamW and RMSProp, and are absent with SGD and Adagrad; the source suggests the normalization of the update may be responsible and does not test that. The loss is stated to be cross-entropy for the transformer and CIFAR-10 experiments and in the paper's conclusion; the paper does not name the loss of the four-layer fully connected network on the synthetic dataset, so nothing here is a statement about a squared loss.
- **The regularization.** Every experiment that shows the cycles has weight decay zero. With weight decay the cycles and the grokking disappear and the validation accuracy is reached quickly, and the source says both that in this regime the model does not become unstable and that weight decay "does not decrease training instability", reporting instability in the loss and accuracy plots of that appendix; the two statements are in the source together and the note does not choose between them. Normalizing the features and the classifier weights likewise gives comparable generalization; at a suitably tuned temperature it avoids the instability on the division and multiplication datasets, while on subtraction training instability appears late in optimization. The cycles are therefore not needed for generalization in the source's own experiments.
- **The claim about grokking is a claim of coincidence.** That grokking happens at the onset of a slingshot is an observation in the settings tried; it is not a derivation that the cycles cause the generalization, and the source names as open questions what causes the plateau and whether generalization can be promoted without the instability.
- **The best checkpoint is not always after a slingshot.** On [[CIFAR-10]] with a vision transformer, the source reports that for some combinations of learning rate and training-set size the best test accuracy comes before the first slingshot, and labels those points as such.

## Relation to other ideas

- **[[Grokking]].** This is one of the accounts of that phenomenon, and the one that looks in the optimizer. The accounts in the wiki that place the cause in the objective — weight decay driving the norm down, a generalizing circuit formed before accuracy rises, a lazy start followed by feature learning — do not name an optimizer; the slingshot account says the cycles are absent with SGD. The source itself reports that weight decay reaches the same generalization without the cycles.
- **[[Catapult mechanism]] and [[Edge of stability]].** The source sets the mechanism against both and gives three differences: the catapult is seen with SGD and the slingshot with adaptive optimizers; the catapult is set by a large learning rate at initialization and does not repeat, while the slingshot repeats; and the slingshot appears late in training, long after perfect training accuracy. The number of steps the catapult's transient takes, fewer than ten, is [[lewkowycz2020large]]'s and not this paper's; the source's own comparison stops at early in training against late. [[Edge of stability]] and [[Progressive sharpening]] concern a sharpness that rises to $2/\eta$ under full-batch gradient descent, and the source notes that the edge of stability is shown for full-batch gradient descent while it observes the slingshot with Adam or AdamW.
- **[[Self-stabilization]] and [[Implicit gradient regularization]].** Both describe a finite step size changing what the dynamics do. The slingshot hypothesis rests on one quadratic example, not an analysis of a trained network.
- **The settings.** Every statement above holds under three conditions and names nothing else: [[No explicit regularization]], the [[Cross-entropy loss|cross-entropy loss]], and an adaptive optimizer — [[Adam]], [[AdamW]] or RMSProp. The source names no model system for the mechanism as a whole and reports it for transformers, convolutional networks, fully connected networks and deep linear networks at once, so no single architecture is named; the model system of its main experiment is [[Modular arithmetic tasks]], which the statements name where they state it. The wiki has no note for RMSProp or for Adagrad, so the optimizers the source rules out are named here and not as conditions.
- **What the source leaves open.** What causes the plateau of the norm growth; whether generalization can be promoted without the training instability; and what the mechanism is, since the source removed its attempts at a definition. None of these is answered on the pages of this wiki that I found.