---
type: result
summary: A mask taken from a trained network, applied to the untrained random initialization, gives far above-chance accuracy, and training the mask alone improves it further.
rigor: empirical
provenance: published
source: "[[zhou2019deconstructing]]"
locator: "Sections 5 and 5.1"
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Applying a mask taken from a trained network to the original untrained random network, with the weights never trained, gives above-chance test accuracy. The large-final-same-sign mask gives 80% test accuracy on MNIST and 24% on CIFAR-10; setting the kept weights to a signed constant instead of their initial values gives up to 86% on MNIST and 41% on CIFAR-10. Training the mask itself with SGD, with the weights frozen at their random initialization, reaches up to 95.3% on MNIST and 65.4% on CIFAR-10.

```quote
In randomly-initialized networks with $\mathsf{large\_final}$ masks, it is not implausible to have better-than-chance performance since the masks are derived from the training process. [...] We can create networks that obtain a remarkable 80% test accuracy on MNIST and 24% on CIFAR-10 without training using this simple mask criterion. [...] By training the $m$ matrix with SGD, we obtained up to 95.3% test accuracy on MNIST and 65.4% on CIFAR-10.
```

## Method

The masks of the heuristic Supermasks are found with one-shot pruning rather than iterative pruning. The weights are never updated. The heuristic masks are compared with two baselines: a network that is untrained and unmasked, and a fully trained network. The learned masks are optimized with SGD and a Bernoulli sampler, and the accuracy reported for them is the best over pruning percentages from 7% to 89%. The networks are the fully connected network for MNIST and Conv-2/4/6 for CIFAR-10, which the source writes Conv2, Conv4 and Conv6.

## Remarks

The authors call such masks **supermasks**. The mask is found using information from training, but the weights are never trained after initialization. The result is for the same small vision networks as the original lottery ticket experiments. The percentages of the first two results are the ones the paper reports in Section 5 for the large-final-same-sign mask, with the initial weights and with signed constants; the last is the number that Section 5.1 reports for the masks trained by SGD. Table 1 of the paper gives higher numbers for learned masks with dynamic weight rescaling, which this note does not report.
