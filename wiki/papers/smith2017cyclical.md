---
type: paper
title: "Cyclical Learning Rates for Training Neural Networks"
authors: [Leslie N. Smith]
year: 2017
venue: "2017 IEEE Winter Conference on Applications of Computer Vision (WACV)"
arxiv: "1506.01186"
doi: 10.1109/wacv.2017.58
summary: Introduces cyclical learning rates, in which the learning rate varies between boundary values instead of being tuned, and the triangular policy that raises it linearly and lowers it linearly over each cycle.
review: draft
---

## What it shows

- Cyclical learning rates (CLR): instead of a monotonically decreasing or fixed learning rate, the rate varies cyclically between a minimum and a maximum boundary, which "practically eliminates the need to experimentally find the best values and schedule for the global learning rates" and reaches near-optimal classification accuracy, often in fewer iterations (Section 1).
- The `triangular` policy is the simplest of the functional forms tried — a triangular window, linearly increasing then linearly decreasing — and is adopted: the paper tried a triangular (linear), Welch (parabolic) and Hann (sinusoidal) window and reports they all produced equivalent results (Section 3.1). The paper also gives `triangular2`, the same policy with the learning-rate difference halved at the end of each cycle, and `exp_range`, in which both boundaries decline by an exponential factor (Section 3.1).
- An LR range test estimates both bounds from one short run in which the learning rate increases linearly from the minimum to the maximum: the point where the accuracy starts to increase and the point where it becomes ragged or falls are good bounds; alternatively `base_lr` is set to a third or a quarter of the largest converging `max_lr` (Section 3.3).
- The cycle length is robust: `stepsize` (half the cycle) is set to 2–10 times the number of iterations in an epoch, at least 3 cycles replace the steps of a constant learning rate, and stopping at the end of a cycle — when the rate is at its minimum and the accuracy peaks — is best (Section 3.2).
- On CIFAR-10 with the Caffe architecture, the `triangular2` policy reaches the 81.4% test accuracy of the fixed-rate baseline in 25,000 iterations rather than 70,000, and a `decay` policy that only lowers the rate reaches 78.5%, "providing evidence that both increasing and decreasing the learning rate are essential for the benefits of the CLR method" (Section 4.1.1, Table 1).
- With ResNets, Stochastic Depth networks and DenseNets on CIFAR-10 and CIFAR-100, and with AlexNet and GoogLeNet on ImageNet, the cyclic policies give similar or better accuracy than the fixed learning rates of the original implementations (Section 4, Tables 3 and 4), and can be combined with adaptive optimizers (Adam, RMSprop, AdaGrad, AdaDelta, Nesterov), for which the benefit is sometimes reduced and, at 25,000 iterations, the accuracy falls below the fixed-rate baseline — Adam 79.8 against 81.4, RMSprop 72.8 against 75.2 — while running to 70,000 iterations recovers it (Section 4.1.1, Table 3).

## Limits

The paper is empirical: it reports classification accuracy on CIFAR-10, CIFAR-100 and ImageNet with convolutional networks and offers no theory, and it says itself that "we believe that a theoretical analysis would provide an improved understanding of these methods" (Section 5). Its account of why cyclic rates work — traversing saddle-point plateaus faster, and keeping the rate near the optimum — is an intuitive argument (Section 3.1), not a result. The paper leaves recurrent architectures untried and names them as future work (Section 5). The bounds it recommends come from a range test specific to each architecture and dataset.
