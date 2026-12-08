---
type: result
summary: For CNN, ResNet and DenseNet models on CIFAR-10 and CIFAR-100, the minimum energy path between two independently trained minima stays close to the loss at the minima, and the barriers shrink with depth and width.
rigor: empirical
provenance: published
source: "[[draxler2018essentially]]"
locator: "Sections 3 and 4, and Table B.1"
about: ["[[Mode connectivity]]"]
uses: ["[[Minimum energy path]]"]
review: draft
---

Let $\mathcal{L}$ be the training loss. In [[draxler2018essentially]], ten minima are obtained for each architecture from multiple random initializations on CIFAR-10 and CIFAR-100, and for pairs of them a [[minimum energy path]] is approximated with AutoNEB, a chain of intermediate parameter vectors that is relaxed under the component of the loss gradient perpendicular to the path while its points are redistributed along the path (Section 3).

The paper reports the following.

- For basic CNNs of several widths and depths, ResNets-20 to -56, and DenseNet-40-12 and DenseNet-100-12-BC, the largest training loss on a found path is at most 8.0 times the average training loss at the minima, and for the deep residual and DenseNet architectures it is close to the minima on the scale of the training loss; the barriers are lower for the deeper and wider architectures (Table B.1 and Section 4.3).
- On the scale of the loss, the highest loss on the paths of the deep residual and DenseNet architectures is small: for ResNet-32 on CIFAR-10 the average training loss at the minima is 0.0057 and the largest on the paths is 0.0097; for DenseNet-100-12-BC the values are 0.0005 and 0.0026 (Table B.1).
- The test error along the paths increases by at most 0.5 percentage points on CIFAR-10 and 2.2 points on CIFAR-100 for the deep architectures, compared with the minima (Section 4.3).
- The paths follow smooth trajectories, and they are between 50% and 2.5 times longer than the straight line between the minima (Section 4.4).

## Method

AutoNEB alternates a small number of nudged-elastic-band iterations with the insertion of new points where the loss between neighbouring points rises above a linear interpolation by more than a threshold, and repeats this for fourteen cycles with a decaying learning rate (Section 4.1 and Appendix A). The largest loss on a path is an upper bound on the true saddle-point loss between its endpoints. Pairs of minima are ordered by a minimum-spanning-tree procedure that tries to replace the worst local paths with better ones (Section 3.2).

## Remarks

- The source writes the path as `p` and calls the parameter vector of largest loss on a path the saddle point. It uses the words energy and loss interchangeably.
- The paths are numerical upper bounds from a heuristic that can stop at a local minimum energy path; the paper does not claim to find the true minimum energy path.
- The result is empirical and is about CIFAR-10 and CIFAR-100 only.
