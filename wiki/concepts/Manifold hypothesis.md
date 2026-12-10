---
type: concept
summary: "Natural image data concentrate near sets of low dimension, and on such a set the sample size needed to reach a given error is set by that dimension."
home: "[[Generalization]]"
prerequisites: ["[[Intrinsic dimension]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Natural image data are described by far fewer variables than the number of pixels, and, under the conditions of the theorem below, a model that interpolates data drawn uniformly from a set of dimension $d_{\mathrm{ID}}$ has a test loss bounded by a constant times $n^{-1/d_{\mathrm{ID}}}$.

**The manifold hypothesis** is the claim that natural data are supported on, or concentrated near, a manifold whose dimension is much smaller than the dimension of the space in which they are recorded. The number of pixels of an image is the dimension of the space it is recorded in, and it is not the number of variables that describe it: the hypothesis says that the set of natural images fills only a small part of that space. The hypothesis matters because the difficulty of learning from a sample can be set by the dimension of the data rather than by the ambient dimension. The evidence for it is estimates of the [[intrinsic dimension (definition)]] of image datasets and of the representations inside a network ([[pope2021intrinsic]], [[ansuini2019intrinsic]]); and a theorem shows what follows from it: a Lipschitz model that interpolates data drawn uniformly from a manifold of dimension $d_{\mathrm{ID}}$ has a test loss bounded by a constant times $n^{-1/d_{\mathrm{ID}}}$ ([[bahri2024explaining]]). It sits between the empirical observation of low-dimensional structure and the theory that derives the exponents of [[neural scaling laws]] from it.

## Intuition

The ambient dimension can be the wrong measure of how hard a learning problem is. To cover a set at a resolution $\varepsilon$, a grid needs a number of points that grows as $\varepsilon^{-d}$ in $d$ dimensions. If the data lie on a manifold of dimension $d_{\mathrm{ID}}$, the same coverage needs only about $\varepsilon^{-d_{\mathrm{ID}}}$ points, because the grid follows the manifold rather than the space around it. The gap between $d$ and $d_{\mathrm{ID}}$ is what the hypothesis asserts, and it is large: [[pope2021intrinsic]] estimate the intrinsic dimension of ImageNet at between 26 and 43, while an image has $224 \times 224 \times 3 = 150528$ pixels.

> [!notation]
> - $\varepsilon$ — the resolution at which a set is covered: the largest distance from a point of the set to the nearest point of the covering.

The same argument gives the rate of a loss. When the labels are noiseless, a model that fits its training data exactly is pinned to the target at the training points, so at a test point its error is controlled by the distance to the nearest training point. That distance falls as $n^{-1/d_{\mathrm{ID}}}$ for $n$ points on a $d_{\mathrm{ID}}$-dimensional manifold, so a Lipschitz model, target and loss give a loss that falls at that rate ([[bahri2024explaining]], Section 2.2.1). In the ambient space the distance would fall as $n^{-1/d}$, which for an image is a rate so slow that no realistic sample size would show it.

Two different dimensions are measured in the evidence. The first is the dimension of the data: the images themselves, in pixel space. The second is the dimension of a representation: the activations of a layer of a trained network, which are points in a space with as many dimensions as the layer has units. [[ansuini2019intrinsic]] measure the second and find it far below the number of units in the layer, reading the profile as an expansion of the dimension in the early layers and a reduction in the later ones.

## The smallest model that shows it

Take the simplest manifold, a curve, so that $d_{\mathrm{ID}} = 1$, embedded in a space of $d$ dimensions. Draw $n$ points independently from the uniform distribution on the curve. The distance from a test point on the curve to the nearest of the $n$ points is of order $1/n$, since the $n$ points divide the curve into $n$ arcs of typical length $1/n$. Let the target be a Lipschitz function on the curve, and let the model fit the target at the $n$ points and be Lipschitz with a constant no larger. Then at the test point the model differs from the target by at most twice that constant times the distance to the nearest training point, so the loss is bounded by a constant times $n^{-1}$. For the squared loss, whose first non-vanishing term in the expansion about a training point is of order two, the same expansion gives $n^{-2}$: [[bahri2024explaining]] note that the exponent is multiplied by the order of that term (Section 2.2.3).

If the same computation is made in the ambient space, the answer is different. A set of $n$ points placed in a $d$-dimensional box covers it only to a resolution of order $n^{-1/d}$, and a Lipschitz function can vary by a constant over that distance. The exponent is therefore one over the dimension of the set on which the data lie. For data that fill a $d$-dimensional box that dimension is $d$; for data on a manifold it is $d_{\mathrm{ID}}$, and the ambient dimension then enters only through the constant.

This is the argument of the theorem below, which states it for a compact manifold of any dimension, for any Lipschitz model, target and loss that vanishes at the target, and which does not require the model to be linear or the manifold to be flat.

## Formal statement

The hypothesis itself is a definition: it names a property of the distribution of the data, and it says nothing about a particular sample.

![[Manifold hypothesis (definition)]]

The consequence that the page uses is a theorem about any Lipschitz model that interpolates data from such a manifold.

![[Resolution-limited scaling with dataset size]]

The theorem writes the dimension of the manifold as $d$; on this page it is $d_{\mathrm{ID}}$, since $d$ is the dimension of the space in which the data are recorded.

The hypothesis is supported by measurements of the intrinsic dimension, first of image data and then of the representations inside trained networks. The first is a measurement of ImageNet in pixel space.

![[The intrinsic dimension of ImageNet is between 26 and 43]]

The second and third are measurements of the representations inside trained convolutional networks: the intrinsic dimension of a representation is far below the width of its layer, and it follows a characteristic profile with depth.

![[The intrinsic dimension of a hidden representation is far below the layer width]]

![[The intrinsic dimension of representations rises and then falls with depth]]

The hypothesis also bears on how many samples a task needs. In a setting where the intrinsic dimension is controlled and the number of pixels is held fixed, the sample complexity follows the intrinsic dimension.

![[Sample complexity grows with the intrinsic dimension of images and not with their number of pixels]]

## Evidence and limits

The estimates of the intrinsic dimension are estimates, and their value depends on the estimator. [[pope2021intrinsic]] use a maximum-likelihood estimator whose result depends on the number of neighbours, and report a range over the values they try (Section 5, Table 1); they say that the estimates on natural images cannot be checked against a ground truth, because the manifold is unknown (Sections 3 and 4). They also compare their estimator with TwoNN and two others, and find that the estimators disagree, on synthetic data and on real datasets (Appendix A.5). [[ansuini2019intrinsic]] use the TwoNN estimator, which for intrinsic dimension above about 20 on a finite sample tends to underestimate the true value, so their numbers are lower bounds there (Section 2). Neither paper exhibits the manifold, and neither measures its dimension independently of an estimator.

The hypothesis is also not established. [[pope2021intrinsic]] describe it as controversial and report the arguments for it rather than a proof (Section 2); the estimates of the intrinsic dimension are evidence for it, not a proof that the data lie exactly on a manifold. The definition says "on or near" for that reason: a finite sample always lies on some manifold, and the content of the hypothesis is that the manifold has low dimension and that the data are concentrated near it.

The theorem assumes more than the hypothesis. It takes the inputs to be drawn uniformly from a compact manifold, the target to be a noiseless Lipschitz function, the model to be Lipschitz and to interpolate the training data, and the loss to be Lipschitz and to vanish at the target. Natural data are only near a manifold, and the bound is asymptotic and carries a constant that depends on the Lipschitz constants, so it gives a rate and not the size of the loss. [[bahri2024explaining]] say that a precise definition of the data manifold is lacking and that their experiments use imperfect proxies, such as nearest-neighbour distances in the final embedding of a trained network (Section 4.1). The relation they measure between the scaling exponent and the intrinsic dimension of standard datasets is less clear than in their teacher-student models (Figure 1b).

The evidence on sample complexity has limits of its own. The controlled experiments of [[pope2021intrinsic]] use images generated by a BigGAN, so the finding is about a synthetic setting in which the intrinsic dimension is controlled (Section 6.1). On real datasets the paper finds sample complexity roughly ordered by the estimated intrinsic dimension, but with cross-overs that the ordering does not explain, and it concludes that the intrinsic dimension is relevant to generalization but not the only feature of the data that sets it (Section 6.2).

The measurements of representations do not show that a low intrinsic dimension causes generalization. [[ansuini2019intrinsic]] find that the intrinsic dimension of the last hidden layer correlates with test accuracy across architectures, but within one architecture retrained from different random initializations they find no correlation, which they attribute to the small variation in accuracy (Appendix A.1.4). The paper describes the intrinsic dimension of the last hidden layer as a predictor and a proxy for the accuracy of a network (Section 3.2), not as its cause.

What the page does not claim: that every natural dataset has a low intrinsic dimension, that the manifold is linear, or that its dimension is known. [[ansuini2019intrinsic]] find that the number of principal components needed for 90 percent of the variance is one or two orders of magnitude above the intrinsic dimension, which they read as evidence that the representations lie on curved manifolds rather than in linear subspaces (Section 3.3).

## Relation to other ideas

- **[[Intrinsic dimension]]** is the quantity the hypothesis is about, and the page on it collects what is known about measuring it. The definition used here is [[intrinsic dimension (definition)]].
- **[[Curse of dimensionality]]** is the obstacle the hypothesis addresses. Without structural assumptions, the number of samples needed for a given accuracy grows exponentially with the input dimension; if the data lie on a manifold of dimension $d_{\mathrm{ID}}$, the relevant size is $d_{\mathrm{ID}}$, and [[pope2021intrinsic]] cite bounds in which the sample complexity of learning a manifold is exponential in its intrinsic dimension and independent of the ambient one (Section 1).
- **[[Theory of neural scaling laws]]** is where the consequence of the hypothesis is used: the resolution-limited exponent of the test loss is one over the dimension of the data manifold, and the page derives it from the spectrum of a kernel as well as from the nearest-neighbour argument.
- **[[Hidden manifold model]]** is a planned model system, described on its hub as high-dimensional inputs generated from a low-dimensional latent space: a tractable stand-in for structured data.
- **[[Overparameterization]]** is the regime of the theorem: the model has more parameters than training examples, fits them exactly, and the sample size is what limits the loss.
- **[[Generalization]]** is the question the hypothesis is usually invoked for. [[pope2021intrinsic]] describe the low-dimensional structure of natural images as underlying a common intuition for the success of deep learning in computer vision (Abstract). The page records what is measured and what is proved about the dimension of the data; it does not show that the hypothesis resolves why overparameterized networks generalize.
