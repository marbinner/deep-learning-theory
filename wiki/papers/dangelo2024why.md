---
type: paper
title: "Why Do We Need Weight Decay in Modern Deep Learning?"
authors: [Francesco D'Angelo, Maksym Andriushchenko, Aditya Varre, Nicolas Flammarion]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2310.04415"
summary: Argues that weight decay changes the training dynamics rather than the capacity, and reports that in low-precision language model training it prevents late-training loss spikes that a run does not recover from.
review: draft
---

## What it shows

- For ResNets trained with multipass SGD on CIFAR-10, Tiny-ImageNet and CIFAR-100, weight decay does not act as a capacity constraint: runs with different weight decay and learning rate can reach the same final parameter norm and the same regularized loss while differing in test error. The paper attributes the difference to the noise scale of SGD, which weight decay combined with a large learning rate keeps from vanishing, and states this as a conjecture about the stationary distribution of the iterates.
- For a GPT-2 model of 124M parameters trained on OpenWebText with AdamW for 50,000 iterations, weight decay gives a lower final training loss, and the paper explains the training curves by an effective learning rate proportional to the learning rate divided by the weight norm.
- The paper reports that with the context length 1024 and bfloat16 precision, runs at learning rate 0.001 without weight decay diverge late in training for all three random seeds, while the same runs in float32 are stable and the runs with weight decay are stable in bfloat16. The loss does not recover after these spikes, which the paper contrasts with the loss spikes of the edge of stability. Lowering the learning rate to 0.0006 also prevents the divergence but trains more slowly; the paper reports weight decay at the higher learning rate as the better remedy.

## Limits

- The experiments are at the scale of a 124M-parameter model, not at the scale of the largest language models, and the paper says so.
- The account of weight decay in the over-training regime rests on a conjecture about the stationary distribution of SGD and on a Gaussian approximation of the gradient noise, not on a proof; the paper states no new theorem.
- The bfloat16 divergence is reported for one architecture, one dataset and one context length; the paper reports the runs for three seeds and for a sweep of learning rate and weight decay, but not for other precisions or other models.
- The paper does not identify the numerical mechanism by which the reduced precision turns a stable float32 run into a diverging bfloat16 run.
