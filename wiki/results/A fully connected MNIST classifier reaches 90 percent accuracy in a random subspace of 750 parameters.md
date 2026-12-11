---
type: result
summary: A fully connected network with 199,210 parameters on MNIST reaches 90 percent of its directly trained validation accuracy with about 750 trainable parameters in a frozen random subspace.
rigor: empirical
provenance: published
source: "[[li2018measuring]]"
locator: "Section 3.1, Figure 2"
assumes: ["[[MNIST]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective, algorithm]
quantity: ["[[Intrinsic dimension of an objective landscape]]"]
about: ["[[Intrinsic dimension]]"]
review: draft
---

Consider a [[multilayer perceptron]] with layer sizes $784$–$200$–$200$–$10$ on [[MNIST]], so that it has $p = 199210$ parameters. Fix the initialization $\theta_0$ and a random matrix $P$ with $p$ rows and $d$ unit-norm columns, and train only the vector $u \in \mathbb{R}^d$, so that the parameters are $\theta = \theta_0 + P u$. As $d$ grows, the validation accuracy rises. It reaches 90 percent of the validation accuracy of the same network trained directly in all $p$ parameters at $d \approx 750$, which is $0.4$ percent of $p$. The [[intrinsic dimension of an objective landscape]] of this problem is therefore estimated at about 750: a random subspace whose dimension is 0.4 percent of $p$ carries the solution.

```quote
We begin by analyzing a fully connected (FC) classifier trained on MNIST. We choose a network with layer sizes 784–200–200–10, i.e. a network with two hidden layers of width 200; this results in a total number of parameters $D=199,210$. [...] A salient initial conclusion is that 750 is quite low. At that subspace dimension, only 750 degrees of freedom (0.4%) are being used and 198,460 (99.6%) unused to obtain 90% of the performance of the direct baseline model.
```

## Method

The estimate is $d_{\mathrm{int90}}$, the smallest subspace dimension at which the validation accuracy reaches 90 percent of the accuracy of the directly trained network (Section 2.2). The paper sweeps the subspace dimension $d$, and at each $d$ trains the vector $u$ by gradient steps in that space while $\theta_0$ and $P$ stay fixed; the vector $u$ is initialized to zero, so training starts at $\theta_0$; the columns of $P$ have unit length and are approximately orthogonal, which makes a step of unit length in $u$ a step of unit length in $\theta$ (Section 2.1). The paper reports a single run for this measurement in Figure 2, oversampling the region around the threshold. It gives the estimate as 750 and reads it as a compression of the network by a factor of 260, from 793 kB to 3.2 kB when only the two random seeds and the 750 trained numbers are stored (Section 3.1).

## Remarks

- The paper does not report the distribution from which $\theta_0$ and $P$ are drawn in this experiment, the loss it trains with, or the optimizer, so those are not in the setup it reports.
- The estimate is not a property of the network alone: it depends on the threshold, on the baseline whose accuracy is the threshold, and on the random subspace, and the paper says that carefully constructed subspaces might be more likely to contain solutions (Section 4).