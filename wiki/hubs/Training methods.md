---
type: hub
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
