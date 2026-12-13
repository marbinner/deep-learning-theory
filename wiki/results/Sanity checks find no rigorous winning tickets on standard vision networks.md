---
type: result
summary: Under a rigorous definition that also asks the dense network to be well trained, magnitude pruning finds no ticket on standard vision networks that both matches it and beats a random reinitialization.
rigor: empirical
provenance: published
source: "[[ma2021sanity]]"
locator: "Sections 2.1, 2.2 and 3.1"
assumes: ["[[Iterative magnitude pruning]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[ImageNet]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Convolutional networks]]"]
supports: ["[[Every dense network contains a winning ticket]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

On ResNet-20, ResNet-32, ResNet-18, VGG-16 and MobileNet-v1 for CIFAR-10 and CIFAR-100, and ResNet-18 and ResNet-50 for Tiny-ImageNet and ImageNet-1K, neither [[Iterative magnitude pruning|iterative magnitude pruning]] nor one-shot magnitude pruning finds a ticket that meets a rigorous definition of the [[Lottery ticket hypothesis]]: at every learning rate and every sparsity tested (59%, 83.2%, 91.4%, 94.5% and 95.6%), a subnetwork that keeps the dense network's initialization either falls more than 0.5 percentage points below the accuracy of a well-trained dense network, or fails to beat a random reinitialization of the kept weights by a clear margin, or both. The tickets that earlier work found are at most "secondary prize tickets": the source shows that the dense networks of earlier work were trained at a small learning rate (0.01 for ResNet-20 and VGG-19 on CIFAR-10) and for an insufficient number of epochs (78 for ResNet-20 on CIFAR-10), which leaves their pretraining accuracy below what the same network reaches with a sufficient training recipe, and the tickets match that lower accuracy. On MobileNet-v1 for CIFAR-10 at 83.2% sparsity the conditions are reached at the boundary; on Tiny-ImageNet and ImageNet-1K no clear secondary prize ticket is found either.

```quote
We carefully examine all the results. Unfortunately, under the rigorous definition of the lottery ticket hypothesis and current ticket searching methods (IMP($\cdot$) and OMP($\cdot$)), no clear Jackpot winning tickets are found, and even tickets that merely reach the boundary of conditions rarely exist.
```

## Method

- The source trains each dense network at several initial learning rates, from extremely small to very large, for 160 epochs on CIFAR-10/100 (learning rate divided by ten after 80 and 120 epochs) and 90 epochs on ImageNet-1K with a cosine schedule; each experiment is run three times ([[ma2021sanity]], Section 3.1). The masks come from a procedure the source calls IMP, which prunes 20% of the remaining weights per iteration until reaching the target sparsity, on the already-trained weights and in one pass — the network is trained once, not retrained between iterations, and the same $\theta_0$ is used in each iteration "to ensure fairness to OMP" (Section 2.2) — or from one-shot magnitude pruning to the same sparsity. The source keeps the notation $\theta_0$ for the initial weights, as [[Winning ticket]] does. The training loss is not named in the paper, so `objective` is left out; the pruning is not the resetting procedure of [[Iterative magnitude pruning]], whose definition retrains the masked network after every pruning round and resets the survivors to their initialization, so `algorithm` is left out too, and the source's definition names the optimizer only as "a decent learning rate". The tickets are found from a dense network trained on the task, not from a random initialization, so `initialization` is left out; the target of each dataset is its classification task, which the dataset conditions above name, so `target` is not left out; `regime` is the sizes the experiment was run at, which the note's summary states.
- The rigorous definition of the source (Section 2.2) asks, for a non-trivial sparsity ratio: the subnetwork keeps the dense network's initialization; trained in isolation with a decent learning rate it reaches "similar accuracy" with the well-trained original network in the same or fewer iterations; it beats a random reinitialization of the same mask by a clear gap; and it beats an equivalently parameterized small-dense network. "Similar accuracy" is within 0.5% for CIFAR-10, 1% for CIFAR-100 and Tiny-ImageNet, 1.5% for ImageNet-1K, and a "clear gap" is over 0.5%.
- The source calls a ticket that meets all of its conditions a Jackpot winning ticket and one that meets all but the comparison with the well-trained network a secondary prize ticket (Section 2.2).

## Remarks

- The note bears on [[Every dense network contains a winning ticket]] as evidence against the hypothesis as stated, without refuting it: the negative finding is about the tickets that current pruning methods find on standard vision networks, under a stricter definition than the one [[frankle2019lottery]] states, and the source itself says that "the odds for getting a Jackpot winning ticket is low, but we believe the Jackpot winning ticket is likely to be existing in a network with an appropriate size and trained using a desirable learning rate" (Section 3.1, which points to Appendix F.2 for the discussion of network size). No network in the study is proved not to contain a ticket; the conjecture says nothing about how a ticket is found, and the source measures what its search methods find.
- The definition the source tests adds two conditions the original conjecture does not name: that the dense network be well trained (an appropriate learning rate and sufficient epochs), and that the ticket beat a random reinitialization and an equivalently sized small-dense network by a clear margin. A ticket that meets the original conjecture but not these can exist and the source's measurements would not see it.
- The finding sharpens what [[Iterative magnitude pruning finds winning tickets in small vision networks]] and [[Winning tickets lose their advantage when reinitialized]] measured: the tickets those report sit at a small learning rate or an insufficient training recipe, where the dense network they are compared with is itself below its best accuracy.
- The note says nothing about the mechanism the conjecture proposes; [[Lottery tickets retrain to the region of the pruning solution]] and [[A repellent loss removes the lottery tickets that iterative magnitude pruning finds]] measure that mechanism separately.
