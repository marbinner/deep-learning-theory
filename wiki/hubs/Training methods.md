---
type: hub
aliases: [Training methods for neural networks]
summary: "The optimizers, learning-rate schedules and losses that networks are trained with, each with the properties that define it."
symbol: '\theta - \eta \nabla L'
---

Each entry below is a catalogue entry: one choice of how a network is trained, with the properties that its definition fixes, the paper that introduced it, and the statements of the wiki about it. The [[catalogue]] shows each family as a table.

## Optimizers

- [[Stochastic gradient descent with momentum|SGD with momentum]] — gradient descent with a heavy-ball momentum term.
- [[Nesterov momentum]] (optimizer) — momentum with the gradient taken at the extrapolated point.
- [[AdaGrad (definition)]] (optimizer) — per-coordinate step sizes divided by the root of the summed squared gradients.
- [[RMSProp]] (optimizer) — per-coordinate step sizes divided by the root of a moving average of squared gradients.
- [[Adam]] — moving averages of the gradient and of its square, with bias correction.
- [[AdamW]] — Adam with weight decay decoupled from the gradient step.
- [[AMSGrad]] (optimizer) — Adam with the maximum of past second-moment estimates.
- [[Adafactor]] (optimizer) — an adaptive optimizer with factored second moments and sublinear memory.
- [[LARS]] (optimizer) — layer-wise adaptive rate scaling for large batches.
- [[LAMB]] (optimizer) — layer-wise adaptive moments for large-batch training.
- [[Lion]] (optimizer) — a sign-based optimizer with momentum, found by program search.
- [[signSGD]] (optimizer) — a step along the sign of the gradient.
- [[Sophia]] (optimizer) — a clipped second-order optimizer with a diagonal Hessian estimate.
- [[Shampoo]] (optimizer) — a preconditioner built from Kronecker factors of the gradient covariance.
- [[K-FAC]] (optimizer) — natural gradient with Kronecker-factored approximate curvature.
- [[SOAP]] (optimizer) — Adam run in the eigenbasis of Shampoo's preconditioner.
- [[Muon]] (optimizer) — momentum orthogonalized by Newton-Schulz iteration, for matrix parameters.
- [[AdEMAMix]] (optimizer) — Adam with a mixture of a fast and a slow moving average of the gradient.
- [[Schedule-free optimization]] (optimizer) — an optimizer that needs no learning-rate schedule, by averaging its iterates.
- [[Adadelta]] (optimizer) — an adaptive method that scales each step by running averages of squared gradients and squared updates.
- [[Adamax]] (optimizer) — the variant of Adam with the infinity norm, from the same paper.
- [[NAdam]] (optimizer) — Adam with Nesterov momentum.
- [[RAdam]] (optimizer) — Adam with a rectified variance term that removes the need for warmup.
- [[AdaBelief]] (optimizer) — Adam with the variance of the gradient around its moving average in place of its second moment.
- [[Lookahead optimizer]] (optimizer) — slow weights that move towards the fast weights of an inner optimizer every few steps.
- [[Adan]] (optimizer) — adaptive Nesterov momentum.
- [[Prodigy]] (optimizer) — a learning-rate-free variant of Adam that estimates the distance to the solution.
- [[D-Adaptation]] (optimizer) — learning-rate-free methods that adapt the step to an estimate of the distance to the solution.
- [[Yogi]] (optimizer) — Adam with an additive update of the second moment.
- [[SM3]] (optimizer) — a memory-efficient adaptive method that keeps second moments over covers of the parameters.
- [[Cautious optimizers]] (optimizer) — the update of an optimizer masked where its sign disagrees with the gradient.
- [[MARS optimizer]] (optimizer) — variance reduction by scaled recursive gradient corrections on top of an adaptive method.
- [[Schedule-free AdamW]] (optimizer) — an optimizer that replaces the learning-rate schedule by iterate averaging.

## Learning-rate schedules

- [[Constant learning rate]] (schedule) — the same learning rate at every step.
- [[Step decay]] (schedule) — the learning rate divided by a factor at fixed steps.
- [[Linear warmup]] — the learning rate raised linearly from near zero over the first steps.
- [[Cosine decay]] — the learning rate lowered along half a cosine.
- [[Linear decay]] (schedule) — the learning rate lowered linearly to zero.
- [[Inverse square root schedule]] (schedule) — the learning rate proportional to the inverse square root of the step, as in the original transformer.
- [[Warmup-stable-decay]] (schedule) — warmup, a long constant phase and a short decay.
- [[Cosine annealing with warm restarts]] (schedule) — cosine decay restarted at intervals.
- [[One-cycle schedule]] (schedule) — a single cycle that raises and then lowers the learning rate.
- [[Exponential decay]] (schedule) — the learning rate multiplied by a constant factor at each step.
- [[Polynomial decay]] (schedule) — the learning rate decayed as a power of the remaining fraction of training.
- [[Cyclical learning rates]] (schedule) — the learning rate swept up and down between two bounds.
- [[Reduce on plateau]] (schedule) — the learning rate divided when the validation loss stops improving.
- [[SGDR]] (schedule) — stochastic gradient descent with warm restarts of a cosine schedule.

## Losses

- [[Cross-entropy loss]] — the negative log-probability of the label.
- [[Squared loss]] — the squared difference between output and target.
- [[Hinge loss]] — the margin loss of support vector machines.
- [[Focal loss]] (loss) — cross-entropy weighted down on examples already classified well.
- [[InfoNCE loss|InfoNCE]] — a contrastive loss that identifies the positive pair among negatives.
- [[Triplet loss]] (loss) — a margin loss on the distances of an anchor to a positive and a negative example.
- [[Next-token prediction (definition)]] (loss) — the likelihood of each token given those before it.
- [[Masked language modelling]] (loss) — the likelihood of masked tokens given the rest of the sequence.
- [[Multi-token prediction]] (loss) — predicting several future tokens at each position.
- [[Denoising score matching]] — the loss of diffusion models: predicting the noise added to the data.
- [[Contrastive loss]] (loss) — the pairwise loss that pulls similar pairs together and pushes dissimilar ones beyond a margin.
- [[Knowledge distillation loss]] (loss) — the cross-entropy against the softened outputs of a teacher network.
- [[Huber loss]] (loss) — squared for small errors and absolute for large ones.
- [[Supervised contrastive loss]] (loss) — a contrastive loss whose positives are the examples of the same class.
- [[VICReg loss]] (loss) — variance, invariance and covariance terms on the embeddings of two views.
- [[Sigmoid contrastive loss]] (loss) — the pairwise sigmoid loss of SigLIP for language-image pretraining.
- [[Unlikelihood loss]] (loss) — a penalty on the probability of tokens that should not be generated.
- [[Mean squared error]] (loss) — the average squared difference between prediction and target.
- [[Dice loss]] (loss) — one minus the Dice overlap, for segmentation.
- [[CTC loss]] (loss) — connectionist temporal classification for unaligned sequences.
