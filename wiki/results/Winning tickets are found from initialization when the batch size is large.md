---
type: result
summary: On CIFAR-10, an IMP-trained ResNet20 or Conv-4 at a batch size of 1024 or 2048 finds lottery tickets from the random initialization at every sparsity, while at small batch sizes it does not beat a random reinitialization.
rigor: empirical
provenance: published
source: "[[maene2022towards]]"
locator: "Section 2, Figure 1"
assumes: ["[[Iterative magnitude pruning]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Lottery ticket hypothesis]]"]
supports: ["[[SGD seeks out a well-initialized subnetwork]]"]
review: draft
---

On [[CIFAR-10]], a [[Iterative magnitude pruning|iteratively magnitude-pruned]] ResNet20 or Conv-4 trained with [[Stochastic gradient descent with momentum|momentum stochastic gradient descent]] finds a [[Winning ticket|winning ticket]] from the random initialization at every sparsity level when the batch size is 1024 or 2048, where the ticket's test accuracy after rewinding to the initialization is as high as the dense network's; at batch sizes of 64 and 128 the same procedure does not beat a random reinitialization of the kept weights. A batch size of 512 is a transitional semistable region where the outcome depends on the seed, and a ten-epoch learning-rate warm-up helps there but not at the large batch size, where the training is already stable. The result holds at every sparsity the source tests; at medium sparsity the optima of successive rounds are not linearly connected, so each round's ticket is a fresh start rather than a rewind to an earlier one.

```quote
Using smaller batch sizes, IMP is not superior to random reinitializations, while it is with larger batch sizes. The increase does not have a binary effect on IMP. There is a transitional semistable region around batch size 512. [...] We also discuss this stabilization on Conv-4 and ResNet50 with similar results; see appendix E.
```

## Method

- The source runs [[Iterative magnitude pruning]] for 25 rounds on CIFAR-10 with ResNet20, Conv-4 and ResNet50, comparing the ticket's test accuracy after rewinding to the initialization with that of a random reinitialization of the kept weights and of the dense network, at batch sizes from 64 upwards (Section 2, Figure 1; Appendix E for Conv-4 and ResNet50). The training is momentum stochastic gradient descent at batch size 128 for ResNet20 and Conv-4, and 1024 for ResNet50 on ImageNet (Table 1), the batch-size sweep varying the batch size around those values.
- The source measures the stability of the training by the linear mode instability: the maximal error increase along the linear path between the solutions of two runs with different SGD noise (Section 2). The training loss is not named in the paper, so `objective` is left unreported.

## Remarks

- Of [[SGD seeks out a well-initialized subnetwork]], the note locates the condition the conjecture leaves implicit: the random initialization is a good start for the sparse subnetwork when the training of the dense network is stable with respect to linear mode connectivity, which a large batch size brings about, and not when it is not. The source states the consequence itself: the lottery tickets found by this procedure "could not have been found without the preceding dense training by iterative magnitude pruning, raising doubts about the use of the lottery ticket hypothesis" (Abstract). The measurements support the conjecture's mechanism only under the stability the source imposes, and they are not a proof or a refutation of the conjecture.
- The source's [[Basin of attraction|basin]] measurements qualify the claim that every lottery ticket retrains to the region of the pruning solution: the barriers between the optima of successive rounds appear at every sparsity except medium, where the source reads the tickets as re-discovering the dense solution from the initialization ([[Lottery tickets retrain to the region of the pruning solution]] measures the same paths at low and high sparsity and finds no barrier between the ticket's solution and the pruning solution).
- The note does not measure what happens between the random initialization and the pruning solution along the training of the sparse network itself, only the accuracy of the rewound ticket against the random reinitialization's; the target and the loss of the training are left unreported.