---
type: result
summary: On synthetic data of a few Gaussian clusters, the number of Hessian eigenvalues above the visible gap equals the number of classes; in the appendix table the count is closer to it under some rules than others.
rigor: empirical
provenance: published
source: "[[sagun2017empirical]]"
locator: "Section 3.1 and Table 1"
shows: ["[[Hessian spectrum]]"]
assumes: ["[[Spectrum measured on the cross-entropy loss of a classifying network]]", "[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]"]
unreported: [data, target, initialization, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A fully connected network with a 100-dimensional input, two hidden layers of 30 units and a $k$-dimensional softmax output is trained on data sampled from $k$ Gaussian clusters, with $k$ in $\{2, 5, 10, 20, 50\}$. In the one experiment of Figure 2 of the source the number of eigenvalues of the exact Hessian above the visible gap matches the number of classes exactly. For the other setups of Table 1 of its appendix the match is not exact under any of its three cutoff rules.

```quote
The number of large eigenvalues that are above the gap in Figure 2 match exactly the number of classes in the dataset. This experiment is repeated for various different setups. Please refer to Table 1 in the appendix for more experiments on this.
```

## Method

The data are $k$ Gaussian clusters drawn in the input space and normalized globally. Training is by stochastic gradient descent, on ReLU and on tanh networks, by full-batch gradient descent and by stochastic gradient descent, with the initial covariance multiplier of the input distribution at 1 and at 10. The Hessian is computed exactly, through Hessian-vector products to machine precision, on a network of about 5,000 parameters. Table 1 of the source counts the eigenvalues above a gap by three rules: the largest consecutive gap, the largest consecutive ratio, and an elbow of the scree plot. In its nineteen rows the count under the largest-consecutive-gap rule equals the number of classes in seven and the count under the scree-plot elbow equals it in six of the fifteen rows for which that rule gives a number; the largest-consecutive-ratio rule equals it in none.

## Remarks

- The count is exact in the experiment of Figure 2 because the data are $k$ well-separated clusters and the network is small. The paper's own account of it is an expectation: that a classification problem with $k$ classes has of order $k$ non-trivial eigenvalues in the first term of its decomposition, which would show as $k$ outliers when the second term is small.
- The source says only that it used "standard pre-processing and initialization methods that are commonly used in practice" and held them fixed across the setups; it does not say at which batch size these runs are done. Both are left out of the setting.
- [[papyan2018full]] reports the same count at the scale of VGG11 on real image data, and hedges it there: "arguably the number of outliers is equal to the number of classes".