---
type: result
summary: "On CIFAR-10 and CIFAR-100, channel-pruned early-bird tickets drawn as early as epoch 20 of 160 retrain to strong accuracy, and some exceed later tickets or the unpruned network."
rigor: empirical
provenance: published
source: "[[you2020drawing]]"
locator: "Section 3.1 and Figure 1"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Lottery ticket hypothesis]]"]
review: draft
---

On [[CIFAR-10]] and [[CIFAR-100]], for VGG16 and PreResNet101 trained by [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]] for 160 epochs, [[Channel pruning by batch-normalization scaling factors|channel pruning]] at epochs as early as 20 produces subnetworks whose retraining from the early weights reaches strong accuracy. Some early-drawn tickets outperform tickets drawn at epoch 160, and some outperform the unpruned dense network. Larger pruning ratios, for example 70%, make drawing good tickets harder. The source calls these subnetworks [[Early-bird ticket|early-bird tickets]] (Section 3.1 and Figure 1).

```quote
Figure 1 reports the accuracies achieved by re-training the tickets drawn from different early epochs. All results consistently endorse that there exist high-quality tickets, at as early as the 20th epoch (w.r.t. a total of 160 epochs), that can achieve strong re-training accuracies. Comparing among different pruning ratios $p$, it is not too surprising to see over-pruning (e.g., $p$ = 70%) makes drawing good tickets harder, indicating a balance that we need to calibrate between accuracy and training efficiency. Two more striking observations from Figure 1: 1) there consistently exist EB tickets drawn at certain early epoch ranges, that outperform those drawn in a later stages, including the “ground-truth” winning tickets drawn at the 160th epoch. [...] 2) some EB tickets are able to outperform even their unpruned, fully-trained models (e.g., the dashlines), potentially thanks to the sparse regularization learned by EB tickets.
```

## Method

The source trains VGG16 and PreResNet101 on CIFAR-10 and CIFAR-100 for 160 epochs with batch size 256, initial learning rate 0.1 divided by ten at epochs 80 and 120, SGD momentum 0.9 and weight decay $10^{-4}$. At each pruning epoch it draws a structured channel mask by keeping the channels with the largest batch-normalization scaling factors to a target pruning ratio $p$, then retrains the masked subnetwork from the weights at that epoch with the same schedule. Figure 1 shows retraining accuracy against the drawing epoch for several pruning ratios, with error bars giving the minimum and maximum over three runs. Since retraining keeps the early weights rather than the original initialization, these are early-bird tickets rather than winning tickets from initialization. The source does not name the loss or the initialization distribution, so `objective` and `initialization` are listed as unreported.

## Remarks

- The measurement is an existence claim across the configurations shown, not a guarantee for every drawing epoch or pruning ratio; the source reports that over-pruning at $p=70\%$ makes good tickets harder to draw (Section 3.1).
- The source reports that larger learning rates make good early-bird tickets emerge earlier, that 8-bit precision during the search still produces early-bird tickets, and that inheriting the early weights outperforms reinitializing the tickets (Sections 3.2, 4.2 and 4.3).
- It reports that on ImageNet at 30% pruning early-bird training is below the unpruned network, so the CIFAR finding does not extend unchanged to that setting (Section 4.3 and Table 3). See [[Early-bird training falls below the unpruned network on ImageNet at moderate pruning]].
