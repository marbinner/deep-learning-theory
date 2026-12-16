---
type: result
summary: "On CIFAR-10, the signs of a rewound ResNet-20 subnetwork at iteration 500 do not preserve its performance when paired with initialization magnitudes, and at iteration 2000 they recover only part of it."
rigor: empirical
provenance: published
source: "[[frankle2020early]]"
locator: "Section 5.1 and Figure 4"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]", "[[Iterative magnitude pruning with rewinding]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Early phase of training]]"]
review: draft
---

On [[CIFAR-10]], for a ResNet-20 subnetwork whose weights are rewound to iteration $k$ by [[Iterative magnitude pruning with rewinding|iterative magnitude pruning with rewinding]], initializing the subnetwork with the signs of the weights at iteration 500 and the magnitudes at initialization lowers its accuracy to that of using both signs and magnitudes from initialization, and below using both signs and magnitudes from iteration 500. At iteration 2000, the signs from iteration 2000 with initialization magnitudes reach similar accuracy to initialization signs with iteration-2000 magnitudes, though both stay below using both from iteration 2000. The source concludes that, contrary to shallower networks, signs are not sufficient in deeper networks (Section 5.1 and Figure 4).

```quote
In Figure 4, we investigate the impact of combining the magnitudes of the weights from one time-point with the signs from another. We found that the signs at iteration 500 paired with the magnitudes from initialization (red line) or from a separate random initialization (green line) were insufficient to maintain the performance reached by using both signs and magnitudes from iteration 500 (orange line), and performance drops to that of using both magnitudes and signs from initialization (blue line). [...] By iteration 2000, however, pairing the iteration 2000 signs with magnitudes from initialization (red line) reaches similar performance to using the signs from initialization and the magnitudes from iteration 2000 (purple line) though not as high performance as using both from iteration 2000. [...] Our results also suggest that counter to the observations of Zhou et al. (2019) in shallow networks, signs are not sufficient in deeper networks.
```

## Method

The source takes an IMP subnetwork of ResNet-20 on CIFAR-10 rewound to iteration $k=500$ or $k=2000$ and retrains it from a hybrid initialization: the signs of the weights at one time point combined with the magnitudes from another. It compares the final evaluation accuracy with the four combinations of signs and magnitudes from iteration 0 and iteration $k$, averaged over five seeds. The paper does not name the training loss or the initialization distribution, so `objective` and `initialization` are listed as unreported.

## Remarks

- This contrasts with [[Only the signs of the initial weights are needed for a winning ticket]], which reports that for small MNIST and CIFAR-10 networks the signs of the initial weights suffice when the kept weights are reset to initialization. The source here reports that in the deeper ResNet-20 the signs at iteration 500 or 2000 do not suffice when paired with initialization magnitudes.
- The source reports that the magnitudes from iteration 500 with signs from initialization remain substantially better than initialization signs and magnitudes, so the failure is not symmetric between signs and magnitudes (Section 5.1).
