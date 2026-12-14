---
type: result
summary: Keeping a winning ticket's mask but drawing new initial weights for its connections removes most of its speed and accuracy advantage.
rigor: empirical
provenance: published
source: "[[frankle2019lottery]]"
locator: "Sections 2 and 3"
uses: ["[[Winning ticket]]"]
supports: ["[[Every dense network contains a winning ticket]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

In LeNet-300-100 on MNIST and Conv-2/4/6 on CIFAR-10, keeping the mask of a [[Winning ticket|winning ticket]] but drawing new initial weights for its remaining connections from the original initialization distribution makes learning progressively slower as the ticket is pruned and lowers test accuracy. In LeNet at $P_\mu = 21\%$ the winning ticket reaches minimum validation loss 2.51 times faster than the reinitialized version and is half a percentage point more accurate. The source reports that at moderate sparsity the structure alone may still lead to better accuracy in Conv-2 and Conv-4, but the original initialization is needed for the advantage at smaller sizes.

```quote
Random reinitialization. To measure the importance of a winning ticket’s
initialization, we retain the structure of a winning ticket (i.e., the mask $m$) but randomly sample a new initialization $\theta^{\prime}_{0}\sim\mathcal{D}_{\theta}$.
[...]
When $P_{m}=21\%$, the winning ticket reaches minimum validation loss
2.51x faster than when reinitialized and is half a percentage point more accurate.
[...]
However, unlike Lenet, test accuracy at early-stopping time initially remains steady and even
improves for Conv-2 and Conv-4, indicating that—at moderate levels of pruning—the structure of the winning tickets alone may lead to better accuracy.
```

## Method

The mask and the pruning schedule are those of [[Iterative magnitude pruning finds winning tickets in small vision networks]]. The remaining weights are reinitialized three times per trial, giving fifteen reinitialized networks per point. The rest of the training procedure is unchanged.

## Remarks

The source also compares randomly reinitialized tickets with random sparse networks of the same size. For LeNet the reinitialized tickets do better, but for the convolutional networks there is no significant difference between the two.
