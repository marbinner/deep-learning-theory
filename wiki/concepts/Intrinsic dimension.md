---
type: concept
summary: "The number of variables that describe a set of data or of representations, or the number of parameters that training really needs, as opposed to the dimension of the space in which they are recorded."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The intrinsic dimension is far below the dimension in which the data or the parameters are recorded: estimates put ImageNet at 26 to 43 variables against 150528 pixels, a representation in a trained convolutional network is orders of magnitude below its layer width, and a fully connected MNIST classifier reaches 90 percent of its accuracy with 750 trainable parameters in a random subspace of its parameter space.

**The intrinsic dimension** of a set of points is the number of variables needed to describe it, as opposed to the number of coordinates in which it is recorded. A sheet of paper is two-dimensional, and a scan of it is a matrix of many pixels: the number of pixels is the ambient dimension and the two directions of the sheet are the intrinsic one. For data and for the representations inside a network, the term names the dimension of the manifold on which the points lie, and that dimension is estimated from the distances between points. The same name is given to a second quantity, the dimension of the subspace of parameters in which a model's training objective can be solved; it is estimated by training in a random subspace and increasing its dimension until the performance reaches 90 percent of that of the best directly trained model. This page covers both, keeps them apart, and reports what the wiki holds about measuring each.

The distinction is not pedantic. The first quantity counts variables of data or of a representation, and is a property of a sample; the second counts the degrees of freedom that training has to determine, and is a property of a model and a dataset together. The estimates of the two are of different orders: the intrinsic dimension of ImageNet is estimated at tens, while the intrinsic dimension of an MNIST objective landscape is estimated at hundreds of parameters. Neither quantity is observed directly, and every number on this page is an estimate with an estimator and a setting attached to it. The [[manifold hypothesis]] is the claim that data have a low intrinsic dimension in the first sense; this page is about the quantity and the measurements, and the hypothesis page draws the consequences.

## Intuition

Take a set of points that lies on a manifold of dimension $d_{\mathrm{ID}}$ inside a space of dimension $d$. To cover the set at a resolution $\varepsilon$, a grid needs a number of points of order $\varepsilon^{-d_{\mathrm{ID}}}$, because the grid follows the manifold; a grid over the whole ambient space needs of order $\varepsilon^{-d}$, which for an image with $d = 150528$ is hopeless at any resolution a sample could reach. The gap between $d$ and $d_{\mathrm{ID}}$ is what the [[manifold hypothesis]] says sets the difficulty of learning from a finite sample.

> [!notation]
> - $\varepsilon$ — the resolution at which a set is covered: the largest distance from a point of the set to the nearest point of the covering.

The word "manifold" is a model of the data and not an observation. A finite set of points always lies on some manifold — the points themselves form a zero-dimensional one — so the content of the statement is that a manifold of low dimension passes near the points, and how near is part of the question. The estimators therefore use only local distances, which carry the dimension of a set without anyone exhibiting the manifold. For points sampled uniformly from a manifold, the ratio of the distance to the second nearest neighbour to the distance to the first follows a Pareto distribution whose parameter is $d_{\mathrm{ID}} + 1$ ([[ansuini2019intrinsic]], Section 2). The TwoNN estimator of that paper inverts this relation, and the maximum-likelihood estimator of [[pope2021intrinsic]] uses the distances to the $k$ nearest neighbours in the same way (Section 3). Both use distances alone, and [[ansuini2019intrinsic]] notes that this is why a large embedding dimension does not by itself degrade the estimate (Section 2).

The second quantity is read from a different object. Fix a model with $p$ parameters $\theta \in \mathbb{R}^p$ and a training objective. The parameter vectors at which the objective is solved form a set $\mathcal{S}$ inside $\mathbb{R}^p$, and the intrinsic dimension of the landscape is its codimension: the number of conditions a solution has to satisfy, and not the number of parameters. A solution set of dimension 990 inside 1000 parameters leaves 10 conditions to satisfy, and the intrinsic dimension is 10 however large $p$ is. The number is estimated by training in a random affine subspace of dimension $d$ and increasing $d$ until a solution appears; if the solution set is a hyperplane, the smallest such $d$ is, almost surely, its codimension.

## The smallest model that shows it

For the landscape, the paper's own toy problem is exact. Let $\theta \in \mathbb{R}^{1000}$ and require the first 100 entries to sum to 1, the next 100 to sum to 2, and so on to the last 100, which sum to 10. Each requirement is one linear equation, so the set of solutions is the intersection of ten hyperplanes: a 990-dimensional affine subspace of the 1000-dimensional parameter space, and $d_{\mathrm{int}} = 1000 - 990 = 10$ ([[li2018measuring]], Section 2). Training in a random subspace of dimension below 10 almost surely misses the solution set, and at dimension 10 the subspace meets it; the paper sweeps the dimension and finds the first solutions at $d = 10$, which is the definition read off the experiment (Section 2.1, Figure 1).

For data, the smallest model is a circle in three dimensions. Take $n$ points equally spaced on a circle in $\mathbb{R}^3$. They lie on a set of dimension one, so $d_{\mathrm{ID}} = 1$ whatever the ambient dimension; a cover of the circle at resolution $\varepsilon$ needs about $\varepsilon^{-1}$ points, and a cover of the surrounding space would need about $\varepsilon^{-3}$. Nothing about the points changes when the same curve is drawn in a space of a million dimensions, and that invariance is what the definition asserts. The empirical question is whether natural data resemble such a set closely enough for the estimate to mean something, and that is what the measurements below address.

## Formal statement

The page uses the definition of the intrinsic dimension of a set of points, which is stated for a manifold on or near which the points lie.

![[Intrinsic dimension (definition)]]

The second quantity has a definition of its own, for the parameter space of a model.

![[Intrinsic dimension of an objective landscape]]

### Data

The first measurements are of image datasets in pixel space. The estimate for ImageNet is tens of variables against 150528 pixels.

![[The intrinsic dimension of ImageNet is between 26 and 43]]

In a setting where the intrinsic dimension is controlled and the number of pixels is held fixed, the number of samples needed to reach a given test error follows the intrinsic dimension rather than the pixel count.

![[Sample complexity grows with the intrinsic dimension of images and not with their number of pixels]]

### Representations

A representation is the vector of activations of a layer, and its ambient dimension is the number of units in that layer. In trained convolutional networks the estimated dimension of the representation is orders of magnitude below that number.

![[The intrinsic dimension of a hidden representation is far below the layer width]]

Across the layers of the same kind of network, the estimate is not constant: it rises in the early layers and falls in the last ones.

![[The intrinsic dimension of representations rises and then falls with depth]]

### Objective landscapes

The measurements in the second sense are of the parameter space. A fully connected network on MNIST reaches 90 percent of its accuracy with a small number of trainable parameters in a random subspace.

![[A fully connected MNIST classifier reaches 90 percent accuracy in a random subspace of 750 parameters]]

Across a family of networks that differ in width and depth, the estimate changes far less than the number of parameters.

![[The intrinsic dimension of the MNIST objective landscape changes little with the width and depth of the network]]

## Evidence and limits

Every number here is an estimate, and each estimator has its own bias. [[pope2021intrinsic]] use a maximum-likelihood estimator whose value depends on the number of neighbours $k$: for ImageNet it reports 26, 38, 43 and 43 at $k = 3, 5, 10, 20$ (Section 5, Table 1), and it says that the positive bias grows with $k$ while the variance falls (Section 3). It cannot check the estimate against a ground truth on natural images, because the manifold is unknown (Section 4). Other estimators disagree with it: on the same datasets TwoNN assigns MNIST a higher dimension than CIFAR-100, which the paper says contradicts both intuition and the other estimators, and on its synthetic validation set both TwoNN and GeoMLE overestimate the dimension while a graph-distance method underestimates it (Appendix A.5). [[ansuini2019intrinsic]] use TwoNN, which for intrinsic dimension above about 20 on a finite sample tends to underestimate, so its values above that point are lower bounds (Section 2), and it reports that the estimate depends on the scale of distances, which it checks by decimating the sample (Section 2). The two main papers therefore use different estimators: the maximum-likelihood estimator of Levina and Bickel in the first, and TwoNN in the second.

The estimate is not a linear dimension. In the last hidden layer of a VGG-16, the number of principal components needed for 90 percent of the variance is about 200 while the TwoNN estimate is about 18, and a synthetic Gaussian dataset with the same second-order moments has an estimate two orders of magnitude larger than the real representation ([[ansuini2019intrinsic]], Section 3.3). A linear estimate of the dimension would miss the manifold, which the paper reads as evidence that the representations lie on curved manifolds rather than in flat subspaces.

The measurements of representations are associations with performance, not causes of it. Across the networks it studies, [[ansuini2019intrinsic]] finds a correlation of 0.94 between the intrinsic dimension of the last hidden layer and top-5 test accuracy (Section 3.2), but within one architecture retrained 50 times from different initializations it finds no correlation (a Pearson coefficient of $-0.003$), which it attributes to the small variation in accuracy across those runs (Appendix A.1.4). Untrained networks have a largely flat profile, and a network trained on randomly permuted labels has a profile that grows again in its second half instead of falling (Sections 3.3 and 3.5). What the page can say is that a low intrinsic dimension of a representation accompanies good performance in the networks where it was measured, not that it produces the performance.

The evidence on sample complexity has limits of its own. The controlled experiment uses images generated by a BigGAN whose intrinsic dimension is bounded above by the number of free latent entries ([[pope2021intrinsic]], Section 6.1), so it is not a measurement on natural images. On real datasets the paper finds sample complexity roughly ordered by the estimated intrinsic dimension, with cross-overs in the low-sample regime that the ordering does not explain, and it concludes that the intrinsic dimension is relevant to generalization but not the only feature of the data that sets it (Section 6.2). Adding noise of increasing dimension to CIFAR-10 raises the estimated dimension, and the sample complexity of the noised datasets is largely ordered by it (Section 6.3); the noise is added by the experimenters and is not found in the data.

The estimates in the second sense depend on what counts as a solution. The paper measures the smallest subspace in which performance reaches 90 percent of a baseline, and says that the dimension at which it reaches 100 percent is much less stable ([[li2018measuring]], Section 2.2). The baseline is another choice: the same 20 networks give a factor of 1.33 against a global baseline and 1.42 against a per-model one (Section S5.1). The subspace is random, and the paper says that carefully constructed linear or non-linear subspaces might be more likely to contain solutions (Section 4). Training on ImageNet had not given a reliable estimate, and the paper reports only that it is above 500k (Section 3.2). All of these estimates are of the dimension of a random subspace in which a solution appears; none of them is a measurement of the data's intrinsic dimension, and the page keeps the two apart.

What the page does not claim: that natural data lie exactly on a low-dimensional manifold, that the manifold is linear, that any estimate here is exact, or that extra parameters are wasted. The landscape result says the opposite of a waste: the paper reads its invariance result as saying that once the parameter space is large enough, extra parameters add dimensions to the set of solutions rather than dimensions that training has to get right ([[li2018measuring]], Abstract).

## Relation to other ideas

- **[[Manifold hypothesis]]** is the claim that natural data lie on or near a low-dimensional manifold, and its page draws the consequences for sample complexity and for scaling. This page supplies the quantity and the measurements that the hypothesis uses; the definition of the first quantity is [[intrinsic dimension (definition)]].
- **[[Curse of dimensionality]]** is the obstacle the first quantity measures: without structure, the number of samples needed for a given accuracy grows exponentially with the ambient dimension, and the intrinsic dimension is the exponent that replaces it.
- **[[Loss landscape]]** is the object of the second quantity. Its page describes the geometry of the objective as a function of the weights; the intrinsic dimension of that landscape is the codimension of its solution set, and is not the dimension of the data.
- **[[Overparameterization]]** is where the two measurements meet. A network can have far more parameters than the number training needs, and the landscape estimate is one way to say how many it needs; the paper's reading of its invariance result is that the extra parameters increase the dimensionality of the solution set ([[li2018measuring]], Abstract).
- **[[Local learning coefficient]]** is another measure of an effective parameter count, from singular learning theory: the exponent with which the volume of the low-loss parameters around a minimum grows as the tolerance shrinks.