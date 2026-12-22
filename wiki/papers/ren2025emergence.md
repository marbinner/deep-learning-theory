---
type: paper
title: "Emergence and scaling laws in SGD learning of shallow neural networks"
authors: [Yunwei Ren, Eshaan Nichani, Denny Wu, Jason D. Lee]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2504.19983"
doi:
summary: "Proves that online SGD on a wide two-layer network learns the directions of a sum of many even functions at sharp times of their own, and that power-law weights then give a power law of the loss in the number of steps."
review: draft
---

## What it shows

The inputs are standard Gaussian. The target is a weighted sum of $P$ copies of one even function, each applied to a direction of its own, and the directions are orthonormal. The function has no Hermite part of degree two, so that its information exponent $\kappa$ is at least four. The network is a sum of $m$ units with the same function, and both layers are trained together by SGD on fresh examples.

> [!notation]
> - $P$ — the number of directions of the target.
> - $\kappa$ — the information exponent of the function that is applied to each direction.
> - $\gamma$ — the exponent with which the weights of the directions fall.

- **Theorem 2.1**: each direction that is learned is picked up by one unit, almost at once, at a time inverse to its weight and to a power of the overlap at the start. The loss is the sum of the squared weights of the directions that are still missing ([[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights]]).
- **Proposition 2.2**: weights that fall as $k^{-\gamma}$ with $\gamma > 1/2$ give a loss that falls as a power of the number of steps and then stays at a floor set by the width ([[The risk of online SGD on a power-law sum of even functions falls as a power of the number of steps until the width stops it]]).
- **Corollary 2.3**: a learning rate chosen from the number of examples gives a power law in that number ([[With a learning rate set by the sample size, the risk of online SGD on a power-law sum falls as a power of the samples]]).
- **Figure 2**: gradient descent on the population loss at $d = 2048$ and $P = 1024$ shows a smooth power law and a floor for each width.

## Limits

- The number of directions is at most a small power of the dimension: the condition of Theorem 2.1 asks for $d$ of at least the order of $P^{16}$.
- The information exponent has to be above two. The proof uses this to show that the directions do not disturb each other, and quadratic functions are left out.
- The directions are orthogonal and the inputs isotropic. The network has the function of the target as its activation.
- The power law is put into the weights of the target. It is not derived from a property of the inputs.
- The run in Figure 2 uses the exact gradient of the population loss and not SGD.
