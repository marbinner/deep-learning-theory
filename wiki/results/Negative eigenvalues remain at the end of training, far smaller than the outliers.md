---
type: result
summary: Training leaves negative Hessian eigenvalues at the point it reaches, orders of magnitude smaller than the positive outliers, so the point is not a local minimum.
rigor: empirical
provenance: published
source: "[[sagun2017empirical]]"
locator: "Section 3.4 and Figures 5 and 6"
shows: ["[[Hessian spectrum]]"]
assumes: ["[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]"]
unreported: [data, target, initialization, algorithm, regime]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

At the point where full-batch gradient descent on a fully connected network stops making progress, the exact Hessian still has negative eigenvalues, and their magnitude is orders of magnitude smaller than that of the large positive ones. The paper plots the ranked negative eigenvalues as a percentage of the spectrum, rather than by rank, for the width sweep and for the two batch sizes, and reports that in both they appear to converge to the same shape.

```quote
Anyhow, we observe that there are a number of negative eigenvalues but their magnitude is much smaller compared to the positive eigenvalues.
```

## Method

Training is run well beyond the point at which the loss stops decreasing meaningfully and the test accuracy stops rising, and the exact Hessian is computed there, through Hessian-vector products to machine precision. The negative eigenvalues are plotted in decreasing order of their percentage of the spectrum rather than of their rank, because the source says that adding weights scales the small eigenvalues proportionally, leaves the number of outliers and the ratio of negative eigenvalues unchanged, and that the negative eigenvalues then "appear to be converging to have the same shape" across the widths of the sweep of Section 3.2 and across the two batch sizes of Section 3.3. The experiments are the width sweep of Section 3.2 on MNIST and the batch-size comparison of Section 3.3 on a subsampled MNIST.

## Remarks

- The existence of negative eigenvalues is the paper's evidence that the algorithm has not located a local minimum. It reads their smallness as confirmation that the second term of its decomposition contributes little to the spectrum, since in that decomposition only that term can be negative.
- [[ghorbani2019investigation]] finds that at initialization large negative eigenvalues dominate the spectrum of a Resnet-32 on CIFAR-10 and disappear in fewer than 1% of the training steps, and that on ImageNet the question whether the negative eigenvalues stay small at the end is less clear: the total $L_1$ energy of the negative eigenvalues at the end is 0.434 against 0.449 for the positive ones, while on CIFAR-10 the $L_2$ energies are 0.025 and 0.179. It attributes the earlier finding to the tiny data sets used.
- Neither source states at which point of the run the spectrum is taken beyond "at the end of training"; the condition on the trajectory is therefore what both measured.