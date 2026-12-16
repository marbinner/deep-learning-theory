---
type: result
summary: "On CIFAR-10, iterative magnitude pruning with rewinding finds ResNet-20 subnetworks matching the dense network at 16.8% of the weights from rewinding iteration 500, with no further gain past 2000."
rigor: empirical
provenance: published
source: "[[frankle2020early]]"
locator: "Section 3 and Figure 1"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]", "[[Iterative magnitude pruning with rewinding]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Early phase of training]]", "[[Lottery ticket hypothesis]]"]
review: draft
---

On [[CIFAR-10]], with ResNet-20 trained by [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]] and pruned by [[Iterative magnitude pruning with rewinding|iterative magnitude pruning with rewinding]], subnetworks whose surviving weights are rewound to iteration $k$ match the performance of the original network with 16.8% of the weights remaining for every rewinding iteration $k \ge 500$. Rewinding past iteration 2000 brings essentially no further improvement. The source trains for 160 epochs with batch size 128, initial learning rate 0.1 divided by ten at epochs 80 and 120, momentum 0.9, weight decay $10^{-4}$, and random flips and crops (Section 3, Table A1 and Appendix A).

```quote
Figure 1 shows the results of the IMP with rewinding procedure, showing the accuracy of ResNet-20 at increasing sparsity when performing this procedure for several rewinding values of $k$.
For $k\geq 500$, sub-networks can match the performance of the original network with 16.8% of weights remaining. For $k>2000$, essentially no further improvement is observed (not shown).
```

## Method

The source trains a dense ResNet-20 on CIFAR-10, then applies iterative magnitude pruning with rewinding: train to completion, prune the 20% of surviving weights with the lowest global magnitudes, rewind the surviving weights to their values at iteration $k$, and repeat to higher sparsity. Figure 1 sweeps the sparsity and the rewinding iteration $k$. All experiments report the mean and standard deviation over five random seeds. The source states that it trains with weight decay and data augmentation but does not name the loss, so `objective` is listed as unreported; it does not state the initialization distribution, so `initialization` is listed as unreported.

## Remarks

- The result restates the rewinding curve of [[frankle2020linear]] for ResNet-20 on CIFAR-10, where the same saturation of the benefit of rewinding later is shown to coincide with the onset of stability to SGD noise. It is empirical and does not say which measurement at iteration 500 identifies the matching sparsity or mask.
- The source reports qualitatively similar curves for the other four networks it studies (ResNet-56, ResNet-18, WRN-16-8 and VGG-13), but the main-body result and Figure 1 are for ResNet-20 (Section 3 and Appendix B).
