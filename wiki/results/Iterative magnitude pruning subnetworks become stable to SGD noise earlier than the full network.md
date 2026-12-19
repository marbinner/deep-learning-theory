---
type: result
summary: "At extreme sparsity, iterative magnitude pruning subnetworks of ResNet-20, VGG-16, ResNet-50 and Inception-v3 become stable to SGD noise earlier than the unpruned networks."
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Section 4.3 and Figure 6"
about: ["[[Onset of linear connectivity]]", "[[Linear mode connectivity]]", "[[Lottery ticket hypothesis]]", "[[Finding a trainable subnetwork early]]"]
uses: ["[[Error barrier]]", "[[Linear mode connectivity (definition)]]", "[[Iterative magnitude pruning with rewinding]]"]
assumes: ["[[Stochastic gradient descent with momentum]]", "[[CIFAR-10]]", "[[ImageNet]]", "[[Instability measured on the test set]]"]
architectures: ["[[Convolutional networks]]"]
shows: ["[[Linear mode connectivity]]"]
quantity: ["[[Error barrier]]"]
unreported: [initialization, objective]
review: draft
---

At the most extreme sparsity for which [[Iterative magnitude pruning with rewinding|iterative magnitude pruning with rewinding]] returns a matching subnetwork at any rewinding step, the subnetworks become stable to SGD noise earlier than the unpruned networks. On [[CIFAR-10]] with [[Stochastic gradient descent with momentum|SGD with momentum]], subnetworks of ResNet-20 (16.8% of weights remaining) and VGG-16 (1.5% per Table 1) become stable at rewinding iterations 500 (0.8% into training) and 1000 (1.6%); on [[ImageNet]] with the same optimizer, subnetworks of ResNet-50 and Inception-v3, both pruned in one shot to 30% of weights remaining, become stable at epochs 5 (5.5%) and 6 (3.5%). In all cases the subnetworks become stable sooner than the unpruned networks, substantially so for ResNet-50 (epoch 5 against 18) and Inception-v3 (epoch 6 against 28). Subnetworks that are stable when rewound to iteration 0 remain stable at every later rewinding point, while those unstable at iteration 0 become stable when rewound later. The source takes a subnetwork to be stable when its instability is below 2% and matching when its accuracy drop from the full network is below 0.2%, as an empirical margin stated in Section 2 under Linear mode connectivity and repeated in the caption of Figure 9 and in Section 4.4; the instability and error it measures with respect to come from the test set ([[Instability measured on the test set]]).

```quote
Concretely, we perform IMP where we rewind to iteration $k>0$ after pruning.
Doing so produces a subnetwork ($W_{k}$, $m$) of the state of the full network at iteration $k$.
We then run instability analysis using this subnetwork.
Another way of looking at this experiment is that it simulates training the full network to iteration $k$, generating a pruning mask, and evaluating the instability of the resulting subnetwork; the underlying mask-generation procedure involves training the network many times in the course of performing IMP.

The blue dots in Figure 6 show the instability of the IMP subnetworks at many rewinding iterations.
Networks whose IMP subnetworks were stable when rewinding to iteration 0 remain stable at all other rewinding points (Figure 6, left).
Notably, networks whose IMP subnetworks were unstable when rewinding to iteration 0 become stable when rewinding later.
IMP subnetworks of ResNet-20 and VGG-16 become stable at iterations 500 (0.8% into training) and 1000 (1.6%).
Likewise, IMP subnetworks of ResNet-50 and Inception-v3 become stable at epochs 5 (5.5% into training) and 6 (3.5%).
In all cases, the IMP subnetworks become stable sooner than the unpruned networks, substantially so for ResNet-50 (epoch 5 vs. 18) and Inception-v3 (epoch 6 vs. 28).
```

## Method

The source performs iterative magnitude pruning with rewinding: train the network to completion, prune weights with the lowest global magnitudes, and rewind the remaining weights to their values at iteration $k$ (Algorithm 2). For ResNet-20 and VGG-16 on CIFAR-10 it runs the procedure iteratively, pruning 20% of the weights, rewinding and repeating until the target sparsity; for the ResNet-50 and Inception-v3 networks on ImageNet it prunes in one shot to the target sparsity for efficiency (Table 1). At each rewinding iteration $k$ it forks two copies of the resulting subnetwork with the same weights, trains them to completion with different samples of SGD noise (different data orders and augmentations), and measures the error barrier along the straight line between the final copies at 30 evenly spaced interpolation points. Each value is averaged over three initializations and three data orders (nine combinations). The networks and hyper-parameters are those of the source's Table 1; the source does not name the training loss anywhere in the paper, and names the initialization only as random, so `objective` and `initialization` are listed as unreported.

## Remarks

- The result is empirical: it reports that stability begins earlier for the sparse subnetworks than for the full networks in these experiments, not that the mask causes stability.
- The step at which the subnetworks become stable still depends on the network and the sparsity: it is not a fixed fraction of training across the four architectures. The source measures it by training two copies of each subnetwork to completion from each rewinding step, which is the cost [[Finding a trainable subnetwork early]] asks its measurement to avoid.
- On [[Finding a trainable subnetwork early]]: at the extreme sparsity where [[Iterative magnitude pruning with rewinding|iterative magnitude pruning with rewinding]] returns a matching subnetwork, the subnetworks of ResNet-20 and VGG-16 on [[CIFAR-10]] and of ResNet-50 and Inception-v3 on [[ImageNet]], trained with [[Stochastic gradient descent with momentum|SGD with momentum]], become stable to SGD noise at rewinding iterations 500, 1000 and epochs 5 and 6, all earlier than the unpruned networks become stable; together with the fact that these rewinding points closely coincide with those where the subnetworks become matching, this is part of what is known on the problem: at these extreme sparsities IMP subnetworks are matching when they are stable, and the rewinding points at which they become matching are close to those at which they become stable, found by an instability measurement that trains two copies to completion.
