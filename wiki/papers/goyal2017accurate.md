---
type: paper
title: "Accurate, Large Minibatch SGD: Training ImageNet in 1 Hour"
authors: [Priya Goyal, Piotr Dollár, Ross Girshick, Pieter Noordhuis, Lukasz Wesolowski, Aapo Kyrola, Andrew Tulloch, Yangqing Jia, Kaiming He]
year: 2017
venue: "arXiv preprint"
arxiv: "1706.02677"
summary: Shows that large-minibatch ImageNet training can match small-minibatch training when the learning rate warms up gradually from a small value to the scaled target, and that training is stable only up to a batch size of 8k.
review: draft
---

## What it shows

- At a large minibatch size the linear scaling rule breaks down when the network is changing rapidly, which commonly occurs in the early stages of training; this can be alleviated by a warmup strategy, using less aggressive learning rates at the start of training (Section 2.2).
- A constant warmup, a small learning rate held for the first epochs and then jumped to the target rate, is insufficient at large batch sizes: the error spikes on the transition and does not fully recover (Section 2.2, Figure 2b).
- Gradual warmup, in which the learning rate ramps linearly from the small-batch value $\eta$ to the large-batch value $\hat{\eta} = k\eta$ over 5 epochs and then follows the original schedule, avoids the sudden increase and allows healthy convergence at the start of training; the results are robust to the exact duration of the warmup (Section 2.2).
- With gradual warmup, 8k-minibatch training matches the training curve of the 256-minibatch baseline: the large-minibatch curve starts higher because of the low learning rate during warmup, then catches up, and after about 20 epochs the two curves match closely (Section 5.2, Figure 2c).
- In Table 1, on ImageNet with ResNet-50 over 5 trials, the no-warmup variant has about 1.2% higher validation error than the small-minibatch baseline, and the gradual-warmup variant is within 0.14% of it: 23.60% ±0.12 for small minibatch against 23.74% ±0.09 for large (Table 1).
- Training is stable for minibatch sizes from 64 up to 8k, the validation error begins to increase beyond 8k, and training diverges beyond 64k minibatches even with gradual warmup (Section 5.3, Figure 1).

## Limits

The results are measured on ImageNet classification with ResNet-50, and with ResNet-101 in one table, with SGD with momentum, at the batch sizes and the epochs of the paper; the claim of matching generalization is a measurement on these settings, not a theorem. The 5-epoch ramp is a choice the paper reports as robust to its exact duration but did not prove optimal. The upper limit of 8k is where the validation error begins to increase and 64k where training diverges, neither a proven bound. The paper attributes the early-training difficulty to the network changing rapidly under the scaled learning rate, but offers no theory for why the ramp fixes it.