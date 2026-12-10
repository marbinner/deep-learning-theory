---
type: result
summary: Across 20 fully connected networks on MNIST, the number of parameters varies by a factor of 24.1 while the estimated intrinsic dimension of the objective landscape varies by a factor of only 1.33.
rigor: empirical
provenance: published
source: "[[li2018measuring]]"
locator: "Section 3.1, Figure 3"
assumes: ["[[MNIST]]", "[[Adam]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective]
quantity: ["[[Intrinsic dimension of an objective landscape]]"]
about: ["[[Intrinsic dimension]]"]
review: draft
---

Take a family of 20 [[multilayer perceptron]]s on [[MNIST]], with a number of hidden layers from 1 to 5 and every hidden layer of width 50, 100, 200 or 400. Across the family the number of parameters $p$ varies by a factor of 24.1, while the [[intrinsic dimension of an objective landscape]] $d_{\mathrm{int90}}$, the smallest random subspace in which training reaches 90 percent validation accuracy, varies by a factor of only 1.33. The extra parameters therefore add dimensions to the set of solutions and not dimensions that training has to get right.

```quote
As one can see, $D$ changes by a factor of $24.1$ between the smallest and largest networks, but $d_{\mathrm{int90}}$ changes over this range by a factor of only $1.33$, with much of this possibly due to noise. Thus it turns out that the intrinsic dimension changes little even as models grown in width or depth!
```

## Method

The 20 networks are the grid of 1 to 5 hidden layers and widths 50, 100, 200 and 400. Training is in a random subspace $\theta = \theta_0 + P u$, with $\theta_0$ and $P$ random and frozen and $u$ initialized to zero, so that training starts at $\theta_0$ (Section 2.1); the paper does not report the distribution from which $\theta_0$ and $P$ are drawn. The estimate is $d_{\mathrm{int90}}$ against a global baseline of 100 percent validation accuracy: the dimension at which the validation accuracy reaches 90 percent (Section 3.1, Figure 3 and its footnote). Each $d_{\mathrm{int90}}$ point is the dimension at which the median of three runs passes the threshold, while the performance at each $d$ is the mean of three runs; the variance of the estimate is from 50 bootstrap samples (Section S5.1). The paper reports that the same sweep was run with [[Adam]] at learning rate 0.001 and with SGD at learning rate 0.1, and that the points of Figure 3 are the Adam runs averaged over three runs (Section S5.4). It also reports the sweep against a per-model baseline, where the estimate varies by a factor of 1.42 rather than 1.33 (Section S5.1, Figure S7).

## Remarks

- The paper reads the invariance as saying that "once a parameter space is large enough to solve a problem, extra parameters serve directly to increase the dimensionality of the solution manifold" (Abstract): the codimension of the solution set stays roughly constant and its dimension grows with the parameter space.
- The family varies width and depth together; the paper does not separate the two, and it does not report whether the estimate depends on the architecture beyond this family.
- The paper does not report the distribution of the initialization or the loss for the sweep, so those are not in the setup it reports.
- The estimate is at a threshold of 90 percent of the baseline; the dimension at which 100 percent is reached is much less stable, which is why the paper measures the 90 percent one (Section 2.2).