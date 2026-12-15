---
type: assumption
summary: The inputs are dense coordinates in a subset of $\mathbb{R}^d$ for small $d$, distributed with uniform density, as in the low-dimensional regression tasks of computer vision and graphics.
axis: data
source: "[[tancik2020fourier]]"
locator: "Section 4"
review: draft
---

The inputs are dense coordinates in a subset of $\mathbb{R}^d$ for small values of $d$ — pixel coordinates, voxel coordinates, points in the bounding box of a shape — and the training points are distributed with uniform density over that subset. This is the setting of the low-dimensional regression tasks of [[tancik2020fourier]], in contrast with high-dimensional points such as the pixels of an image reshaped into a vector, which are sparsely distributed.

```quote
Machine learning analysis typically addresses the case in which inputs are high dimensional points (e.g. the pixels of an image reshaped into a vector) and training examples are sparsely distributed.
In contrast, in this work we consider low-dimensional regression tasks, wherein inputs are assumed to be dense coordinates in a subset of $\mathbb{R}^{d}$ for small values of $d$ (e.g. pixel coordinates).
```

## Remarks

- The source names the uniform density of the training points in Section 4 as its reason for wanting the composed kernel to be shift-invariant; the mapping of [[A Fourier feature mapping makes the composed neural tangent kernel stationary]] makes the composed NTK stationary, which the source describes as acting as a convolution kernel over the input domain, and the trained network's output as a convolution of that kernel with a weighted Dirac delta at each training point (their Equation 9).
- The source writes the inputs as code `v` in the mapping of its Equation (5), in $[0,1)^{d}$; the condition says nothing about the labels or the target function.
