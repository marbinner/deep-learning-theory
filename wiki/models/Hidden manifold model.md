---
type: model
summary: "High-dimensional inputs generated from a low-dimensional latent space, a tractable stand-in for structured data."
home: "[[Model systems]]"
prerequisites: []
frameworks: []
explains: []
review: draft
---

> [!claim]
> A tractable model of structured data — low-dimensional Gaussian latents folded into high-dimensional inputs, with labels that depend on the latent position — for which closed-form analyses of the learning of two-layer networks and of linear models exist: a Gaussian equivalence property for the local fields, integro-differential equations of motion for online SGD checked against simulations, and a replica formula conjectured exact.

## Definition

![[Hidden manifold model (definition)]]

The definition follows the source that named the model ([[goldt2020hidden]], Section II); [[gerace2021generalisation]] study the same dataset with the feature matrix transposed and a single label direction in place of the two-layer teacher.

## Why theory uses it

Real data sets are structured: the inputs of MNIST or CIFAR10 are images, so they live in a space of hundreds or thousands of pixels, but the images that can be recognised span a much lower-dimensional manifold within it — estimates of the dimension put it at around 14 for MNIST and 35 for CIFAR10, against 784 and 3072 pixels, which the source takes from earlier work ([[goldt2020hidden]], Section I). A theory of learning that assumes i.i.d. Gaussian inputs cannot see this structure, and the canonical teacher-student setup is "blind to even basic statistical properties of real-world data sets such as their covariance structure" ([[goldt2020hidden]], Section I). The hidden manifold model keeps the two ingredients the source names — inputs on a lower-dimensional manifold and labels that depend on the manifold position — and gives them up to a closed-form analysis: a Gaussian equivalence property for the local fields, integro-differential equations of motion for online SGD checked against simulations, and a replica formula conjectured exact but not proved:

- [[The hidden manifold dataset is equivalent to a noisy linear model for the local fields of a two-layer network|The Gaussian equivalence property]]: in the limit in which the input and latent dimensions grow together, the local fields of a two-layer network are jointly Gaussian, and the folded inputs behave for those fields like a linear model with Gaussian noise. The property holds for deterministic or learnt feature matrices, not only random ones.
- [[Online SGD on the hidden manifold model follows closed integro-differential equations for its order parameters|Closed equations of motion for online SGD]]: with each example seen once, the order parameters of the student follow integro-differential equations whose solution gives the generalisation error at all times.
- [[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula|A replica formula for linear models]]: for a ridge-regularised generalised linear model on the same inputs, the generalisation error is an average over a two-dimensional Gaussian whose covariance solves saddle-point equations.

## What it reproduces

- [[Double descent]] with its peak at the interpolation threshold: the replica formula of [[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula]] puts the peak of the square loss at one feature per sample and the peak of the logistic loss at linear separability, tending to Cover's threshold $\alpha^\star = 2$ as the samples per input dimension tend to zero ([[The double descent peak on the hidden manifold dataset sits at the interpolation threshold of the loss]]).

> [!notation]
> - $\alpha^\star$ — Cover's threshold: the number of samples per input dimension at which the data become linearly separable, in the limit of a large input dimension.
- The existence of hard and easy examples: in simulations of memorisation with an unrealisable teacher, the hidden manifold data set and the structured-input teacher have easy examples while the Gaussian-input teacher-student setup does not, which the source reads as making the model "a more realistic model of image-like data than the canonical teacher-student setup" ([[goldt2020hidden]], Section V.2, Figure 9).
- The effect of the latent dimension: the phase diagram of the analysis maps the generalisation error in the plane of the samples per input dimension and the latent ratio; when the latent dimension is small relative to the input dimension a regularised linear model still "disentangles" the hidden manifold and generalises well, and the error deteriorates as the latent ratio grows ([[gerace2021generalisation]], Section 3.3).
- The superiority of orthogonal over Gaussian random features: the formula predicts, and simulations confirm, that orthogonal projections reach the kernel limit with fewer features, an instance of the "unreasonable effectiveness of structured random orthogonal embeddings" ([[gerace2021generalisation]], Section 3.2).

## What it leaves out

- Depth: the replica analysis covers generalised linear models, not trained networks ([[gerace2021generalisation]], Section 1.1), and the integro-differential analysis covers two-layer students; multi-layer networks and multi-layer generators are listed as future work ([[goldt2020hidden]], Section VI).
- Repeated passes: the closed-form results rely on each example being fresh, as in [[One-pass SGD]]; with several epochs the weights and the inputs correlate and the analysis does not cover it ([[goldt2020hidden]], Section VI).
- Realistic label structure: the labels are a function of the latents, drawn from a teacher acting on them; a more realistic model would condition the latent representation on the label, $p(q \mid y)$ — the source writes it `p(c|y)` — which the paper lists as an extension ([[goldt2020hidden]], Section VI).
- Curved manifolds: the manifold is flat before the folding map $\varphi$ acts; a data manifold curved in the input space, as the [[Manifold hypothesis]] describes natural data, is outside the model.
- The replica formula is conjectured exact but not proved beyond its Gaussian-projection special case, and the equations of motion for online SGD have no proved global convergence ([[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula]], [[Online SGD on the hidden manifold model follows closed integro-differential equations for its order parameters]]).