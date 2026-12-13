---
type: result
summary: "On CIFAR-10 with ResNet20, iterative magnitude pruning rewound to the initialization beats a random reinitialization of the kept weights at large batch sizes and not at small ones, with a transitional region around a batch size of 512."
rigor: empirical
provenance: published
source: "[[maene2022towards]]"
locator: "Section 2, Figure 1"
assumes: ["[[Iterative magnitude pruning]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

On [[CIFAR-10]], a ResNet20 trained with [[Stochastic gradient descent with momentum|momentum stochastic gradient descent]] and pruned by [[Iterative magnitude pruning|iterative magnitude pruning]], with each round rewound to the random initialization, finds subnetworks that beat a random reinitialization of the kept weights when the batch size is large, and does not when it is small. The change is not abrupt: around a batch size of 512 there is a transitional, semistable region, where a long learning-rate warm-up of ten epochs helps. At large batch sizes the training is already stable and the warm-up has little effect. The source reports similar results for Conv-4 and ResNet50 in its Appendix E, and ties the success of the procedure to a low linear mode instability of the training (Section 2, Figure 2).

```quote
Using smaller batch sizes, IMP is not superior to random reinitializations, while it is with larger batch sizes. The increase does not have a binary effect on IMP. There is a transitional semistable region around batch size 512. [...] We also discuss this stabilization on Conv-4 and ResNet50 with similar results; see appendix E.
```

## Method

- The source runs [[Iterative magnitude pruning]] on CIFAR-10 with ResNet20 and compares the test accuracy of the subnetwork rewound to the initialization with that of a random reinitialization of the kept weights, for several batch sizes, with and without a warm-up, averaged over 3 seeds (Section 2, Figure 1). Its default training of ResNet20 is momentum stochastic gradient descent at batch size 128 (Table 1); Appendix E repeats the comparison for Conv-4, which it first destabilizes with a low batch size, and for ResNet50 on ImageNet.
- The source measures the stability of the training by the linear mode instability: the maximal error increase along the linear path between the solutions of two runs with different SGD noise (Section 2). The training loss is not named in the paper, so `objective` is left unreported.

## Remarks

- The note bears on [[SGD seeks out a well-initialized subnetwork]] without supporting it. The source reads its results as strong credence for the view that lottery tickets retrain to the same regions as the solution of the dense training, and draws the consequence that "existing lottery tickets could not have been found without the preceding dense training by iterative magnitude pruning, raising doubts about the use of the lottery ticket hypothesis" (Abstract). On that reading the start of a ticket is good because of the solution it was pruned from, not because stochastic gradient descent found a well-initialized subset of a dense network. The source does not test the conjecture as stated.
- The source's [[Basin of attraction|basin]] measurements qualify the claim that every lottery ticket retrains to the region of the pruning solution: the barriers between the optima of successive rounds appear at every sparsity except medium, where the source reads the tickets as re-discovering the dense solution from the initialization ([[Lottery tickets retrain to the region of the pruning solution]] measures the same paths at low and high sparsity and finds no barrier between the ticket's solution and the pruning solution).
- The note does not measure what happens between the random initialization and the pruning solution along the training of the sparse network itself, only the accuracy of the rewound ticket against the random reinitialization's; the target and the loss of the training are left unreported.