---
type: paper
title: "Sanity Checks for Lottery Tickets: Does Your Winning Ticket Really Win the Jackpot?"
authors: [Xiaolong Ma, Geng Yuan, Xuan Shen, Tianlong Chen, Xuxi Chen, Xiaohan Chen, Ning Liu, Minghai Qin, Sijia Liu, Zhangyang Wang, Yanzhi Wang]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2107.00166"
summary: Revises the lottery ticket hypothesis with rigorous conditions on the training recipe, and finds by experiment that no ticket meets them on standard vision networks; tickets of earlier work match a poorly trained dense network.
review: draft
---

## What it shows

- Gives a rigorous definition of the [[Lottery ticket hypothesis]] that adds a sufficient training recipe for the dense network, a non-trivial sparsity, an advantage over a random reinitialization and an advantage over an equivalently sized small-dense network, and considers the tickets of earlier work to be, at most, secondary prize tickets, because the dense networks they are compared with were not well trained.
- Measures the hypothesis on ResNet-20, ResNet-32, ResNet-18, VGG-16 and MobileNet-v1 on CIFAR-10 and CIFAR-100, and on ResNet-18 and ResNet-50 on Tiny-ImageNet and ImageNet-1K, over a range of learning rates, and finds no ticket that meets its rigorous conditions ([[Sanity checks find no rigorous winning tickets on standard vision networks]]): tickets that match the well-trained dense network do not also beat a random reinitialization by a clear margin, and tickets that beat it by a clear margin do not match the well-trained dense network.
- Finds that whether a ticket is found at all is highly correlated with the learning rate and the training length: at a small learning rate or with an insufficient training recipe the tickets of earlier work appear, and at a larger learning rate with sufficient training they do not, and the previous "winning tickets" are at most secondary prize tickets that match a poorly trained dense network.
- Reports that the authors conjecture the degree of over-parameterization is highly related to whether a ticket is found, that [[Iterative magnitude pruning]] is more preferable than one-shot magnitude pruning when the network has residual connections and has no advantage over it when it does not, and that at small learning rates the kept weights of a ticket correlate positively with the weights of the trained network.

## Limits

- The measurements are experiments on vision classification networks, not a proof or a disproof of the hypothesis in general; the authors say "the odds for getting a Jackpot winning ticket is low, but we believe the Jackpot winning ticket is likely to be existing in a network with an appropriate size and trained using a desirable learning rate" (Section 3.1, pointing to Appendix F.2 for the discussion of network size).
- The rigorous definition is stricter than the one [[frankle2019lottery]] states: it compares with the accuracy of a well-trained dense network and asks for an advantage over a random reinitialization, so a negative finding under it does not refute the hypothesis as originally stated.
- The training loss of the experiments is not named in the paper, and the sparsity ratios tested are 59%, 83.2%, 91.4%, 94.5% and 95.6%.
