---
type: result
summary: A mask chosen from a trained network, applied to the untrained random initialization, gives far above-chance accuracy, and training the mask alone improves it further.
rigor: empirical
provenance: published
source: "[[zhou2019deconstructing]]"
locator: "Section 5"
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Applying a large-final mask from a trained network to the original untrained random network, with no training of the weights, gives above-chance accuracy. The large-final-same-sign mask gives 80% test accuracy on MNIST and 24% on CIFAR-10; replacing the weights by signed constants gives up to 86% on MNIST and 41% on CIFAR-10. Training the mask itself, with the weights frozen at their random initialization, reaches up to 95.3% on MNIST and 65.4% on CIFAR-10.

## Method

The mask is found with one-shot pruning rather than iterative pruning. The weights are never updated. The heuristic masks are compared with an untrained and unmasked baseline, which is at chance, and with a fully trained network. The learned masks are optimized with stochastic gradient descent through a Bernoulli sampler, and the best accuracy over pruning percentages from 7% to 89% is reported. The networks are the fully connected network for MNIST and Conv-2/4/6 for CIFAR-10.

## Remarks

The authors call such masks **supermasks**. The mask is found using information from training, but the weights are never trained after initialization. The result is for the same small vision networks as the original lottery ticket experiments.
