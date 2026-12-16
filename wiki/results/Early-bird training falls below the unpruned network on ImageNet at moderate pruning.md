---
type: result
summary: "On ImageNet, ResNet18 and ResNet50 with channel pruning at 30% are below the unpruned network, including early-bird training; at 10% ResNet18 improves by 0.27 points."
rigor: empirical
provenance: published
source: "[[you2020drawing]]"
locator: "Section 4.3 and Table 3"
assumes: ["[[ImageNet]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
uses: ["[[Early-bird ticket]]", "[[Channel pruning by batch-normalization scaling factors]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Lottery ticket hypothesis]]"]
review: draft
---

On [[ImageNet]], with ResNet18 and ResNet50 trained for 90 epochs, early-bird training with channel pruning at a ratio of 30% has top-1 accuracy below the unpruned network for both models. At 10% pruning, early-bird training on ResNet18 improves top-1 accuracy by 0.27 percentage points over the unpruned network. The source reports that all the methods it compares start to yield accuracy reductions at a pruning ratio of only 30% (Section 4.3 and Table 3).

```quote
1) When training ResNet18 on ImageNet, EB Train achieves a better accuracy (+0.27%) over the unpruned one while introducing 10% channel sparsity; [...] 3) Different from the results on CIFAR-10/100 shown in Table 2, all methods performed on ImageNet (a harder dataset) start to yield accuracy reductions (-1.72% $\sim$ -3.55%) for ResNet18/50 with a pruning ratio of only 30%, compared with the unpruned one.
```

## Method

The source trains ResNet18 and ResNet50 on ImageNet for 90 epochs following the ImageNet setting of Liu et al. (2018b), searches for an early-bird ticket by structured channel pruning with SGD updates (Algorithm 1), and retrains the ticket. Table 3 reports top-1 and top-5 accuracy relative to the unpruned network for NS, SFP, ThiNet and early-bird training at channel pruning ratios of 10%, 30%, 50% and 70% where reported. The paper does not state the loss or its initialization distribution, so `objective` and `initialization` are listed as unreported.

## Remarks

- For ResNet18, the source reports that early-bird training at 10% channel sparsity exceeds the unpruned network by 0.27 points, and at 30% is below it. For ResNet50 it reports that early-bird training at 30% is below the unpruned network and beats the other methods on accuracy and total training cost.
- The source states that its ImageNet result differs from the CIFAR-10/100 results, where early-bird tickets are comparable to or better than the unpruned network (Section 4.3 and Table 2).
- The result is empirical and compares against baselines run under the source's settings; it does not certify that no measurement or pruning method can match the dense network on ImageNet.
