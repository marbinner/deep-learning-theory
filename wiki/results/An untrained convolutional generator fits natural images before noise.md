---
type: result
summary: An untrained convolutional generator fitted by gradient descent to a single target image converges faster on a natural image and the same image with noise than on randomly permuted pixels or white noise.
rigor: empirical
provenance: published
source: "[[ulyanov2020deep]]"
locator: "Section 2.1 and Figure 4"
assumes: ["[[Image restoration task]]", "[[Deep image prior (definition)]]", "[[Hourglass convolutional generator (definition)]]", "[[Random initialization of the generator parameters]]", "[[Squared loss]]", "[[Adam]]", "[[A single degraded image is the only data]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [regime]
shows: ["[[Deep image prior]]"]
review: draft
---

Fit an untrained [[Hourglass convolutional generator (definition)|hourglass convolutional generator]] from [[Random initialization of the generator parameters|random initialization]] to a single target image by minimizing the [[Squared loss|squared Euclidean distance]] between its output and the target, using [[Adam]] as in the [[deep image prior (definition)|deep image prior]]. In the experiment of the source with a target image $x_0$, the optimization is much faster when $x_0$ is a natural image or the same image with additive noise than when the pixels of the image are randomly permuted or when $x_0$ is white noise. The source reports that the parametrization can eventually fit noise as well, but that it does so reluctantly, offering high impedance to noise and low impedance to signal.

```quote
Figure 4 shows the value of the energy $E(x;x_{0})$ as a function of the gradient descent iterations for four different choices for the image $x_{0}$: 1) a natural image, 2) the same image plus additive noise, 3) the same image after randomly permuting the pixels, and 4) white noise. It is apparent from the figure that the optimization is much faster for cases 1) and 2), whereas the parametrization presents significant “inertia” for cases 3) and 4).
Thus, although in the limit the parametrization can fit noise as well, it does so very reluctantly. In other words, the parametrization offers high impedance to noise and low impedance to signal.
```

## Method

The experiment is the basic reconstruction problem of Section 2.1: given a target image $x_0$, minimize $E(f_\theta(z); x_0) = \lVert f_\theta(z) - x_0 \rVert^2$ over the parameters $\theta$ of the generator with a fixed random input tensor $z$ (Equations (3) and (4) of the source). The four targets are a natural image, the same image plus additive noise, the same image after randomly permuting its pixels, and white noise. Figure 4 of the source plots the energy against the number of gradient descent iterations for each. The source does not list separate hyperparameters or iteration counts for this figure; it states that its experiments use an encoder-decoder architecture and Adam (Section 4).

## Remarks

- This is an observation about the speed of optimization, not about what the generator can represent: the source says that in the limit the parametrization can fit noise as well.
- The source reports the curves of Figure 4 without numerical convergence times.
- The description of the network as having high impedance to noise and low impedance to signal is the source's own interpretation of the curves.
