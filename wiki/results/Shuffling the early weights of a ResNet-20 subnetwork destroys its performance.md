---
type: result
summary: "On CIFAR-10, shuffling the weights of a rewound ResNet-20 subnetwork at iteration 500 or 2000, globally or within layers, lowers its accuracy to that of the original initialization."
rigor: empirical
provenance: published
source: "[[frankle2020early]]"
locator: "Section 5.2 and Figure 5"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]", "[[Iterative magnitude pruning with rewinding]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Early phase of training]]"]
review: draft
---

On [[CIFAR-10]], shuffling the weights of a ResNet-20 subnetwork rewound to iteration $k=500$ or $k=2000$ globally or within layers reduces its eventual accuracy to no better than that of the original initialization. Shuffling within convolution filters lowers accuracy less, and the source reports that this tracks the smaller effective perturbation of that shuffle. The source concludes that the distribution of weights after the early phase is already highly non-independent (Section 5.2 and Figures 5 and 8).

```quote
To measure this, we permuted the weights at iteration $k$ within various structural sub-components of the network (globally, within layers, and within convolutional filters).
If networks are robust to these permutations, it would suggest that the weights in such sub-compenents might be approximated and sampled from.
As Figure 5 shows, however, we found that performance was not robust to shuffling weights globally (green line) or within layers (red line), and drops substantially to no better than that of the original initialization (blue line) at both 500 and 2000 iterations. [...] Shuffling within filters (purple line) performs slightly better, but results in a smaller overall perturbation ($0.0\pm 0.092$ for $k=500$) than shuffling layerwise ($0.0\pm 0.143$) or globally ($0.0\pm 0.144$), suggesting that this change in perturbation strength may simply account for the difference.
```

## Method

The source takes an IMP subnetwork of ResNet-20 on CIFAR-10 rewound to iteration $k=500$ or $k=2000$ and permutes its weights at iteration $k$ globally, within layers, or within convolution filters before retraining the masked subnetwork. It measures the final evaluation accuracy over five seeds and relates it to the standard deviation of the difference between the perturbed and original weights. The paper does not name the training loss or the initialization distribution, so `objective` and `initialization` are listed as unreported.

## Remarks

- The source reports that shuffling only weights with the same sign improves the layerwise shuffle slightly at $k=500$ and substantially at $k=2000$, and recovers more of the filterwise shuffle, which it attributes to preserving the signs from the rewinding iteration (Section 5.2 and Figure 6).
- It reports that Gaussian noise added to the weights at iteration $k$ degrades accuracy with the effective noise scale, and that perturbations mixing signs and magnitudes from different points in training aligned least well with this pattern (Section 5.3). The shuffling result is empirical and does not prove that the weights are individually essential.
