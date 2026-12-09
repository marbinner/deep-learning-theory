---
type: phenomenon
summary: "The curvature of the loss has a bulk of eigenvalues near zero and a few large outliers."
home:
  - "[[Optimization]]"
  - "[[Phenomena]]"
prerequisites: ["[[Sharpness]]", "[[Loss landscape]]"]
frameworks: ["[[Random matrix theory]]"]
models: []
status: partial
review: draft
---

> [!claim]
> The spectrum of the Hessian of the loss of a trained classifying network is a dense bulk of eigenvalues near zero with a small number of eigenvalues isolated from it, and the sources that count them put the number at of the order of the number of classes.

**Hessian spectrum** is the shape of the eigenvalue distribution of the Hessian of the training loss at an iterate of training. The two-part shape was first seen on small networks by [[sagun2016eigenvalues]], who called the two parts the bulk and the edges and reported that the bulk tracks the architecture while the edges track the data. [[sagun2017empirical]] computed the exact Hessian of small trained networks, counted the outliers against the number of classes, and gave a rank account of why they are few. [[papyan2018full]] found the same structure at the scale of a 28-million-parameter network on real images, [[ghorbani2019investigation]] measured it at every point of the training of an ImageNet-scale network, and [[papyan2019measurements]] traced its outliers to the per-class means of the gradient factors. It matters because the largest eigenvalue of the Hessian is the [[Sharpness|sharpness]], the quantity that the step size of a gradient method has to respect ([[Edge of stability]]), and because a spectrum with almost all of its mass near zero says that a trained network is flat in nearly every direction at once.

## The phenomenon

The observation is stated as a result note, with the settings each source reports.

![[The Hessian spectrum of a deep network is a dense bulk plus a few isolated outliers]]

The bulk holds almost all of the eigenvalues. [[papyan2018full]] attributes the concentration at zero to the number of parameters being large next to the number of training examples, and locates the outliers separately, by a rank-$C$ deflation of the operator followed by quadrature on what is left. The count of outliers is the paper's own hedge: it says the number is "arguably" the number of classes, and its deflation step assumes that number.

The outliers are not a property of every trained classifier. [[ghorbani2019investigation]] measures the ratio of the largest Hessian eigenvalue to an eigenvalue of a rank chosen beyond the outliers throughout training, and finds it much larger in a network without batch normalization than in one with it, at every point of training and on three architectures.

![[Batch normalisation keeps the Hessian free of large outliers]]

Two further properties of the spectrum at a trained point are measured on the same architecture. At initialization large negative eigenvalues dominate the spectrum of a Resnet-32 on CIFAR-10 and disappear in fewer than one percent of the training steps; the spectrum is then almost entirely flat, with more than $99.99\%$ of the eigenvalues close to zero ([[ghorbani2019investigation]], Section 3). And almost all of the energy of the mini-batch gradient lies in the subspace spanned by the ten dominant Hessian eigenvectors of a network without batch normalization.

![[Top-Hessian subspace holds almost all of the gradient at a trained point]]

The largest eigenvalue is not a stable function of the run. [[ghorbani2019investigation]] tests the hypothesis that a lower learning rate gives a sharper optimum, and finds the opposite: after the drop the large eigenvalues contract and the density is lower at every eigenvalue but those near zero.

![[Lowering the learning rate contracts the large Hessian eigenvalues]]

## The smallest model that shows it

The two-part structure was seen first on networks of a few thousand parameters, where the whole Hessian can be computed exactly rather than estimated, and where growing the network leaves the isolated eigenvalues alone.

![[Number of Hessian outliers matches the number of classes on synthetic cluster data]]

The count there is exact in the paper's one Figure 2 experiment, on data of $k$ well-separated Gaussian clusters and a network with a $k$-dimensional softmax output. [[sagun2016eigenvalues]] had already seen two isolated eigenvalues on two Gaussian blobs in the plane and reported that raising the parameter count from 18 to 434 adds only to the concentration at zero; it does not count the outliers against the number of classes. [[sagun2017empirical]] expects the count to follow from a rank argument: near a minimum the Hessian is approximated by a sum of rank-one matrices with one per training example, so a network with more parameters than examples has many trivial eigenvalues, and it expects the few directions that the data separates to stand out as outliers when the second term of the decomposition is small.

![[Generalized Gauss-Newton decomposition]]

The same rank argument predicts what widening does, and [[sagun2017empirical]] measured it: raising the hidden width from 10 to 70 on a fixed 1,000 examples of MNIST leaves the shape of the largest eigenvalues unchanged.

![[Widening a network scales the bulk of its Hessian spectrum and leaves the outliers alone]]

Training itself also moves the spectrum, and on the same small networks a large batch and a small batch end at points with different outliers.

![[Larger batches end training at points with larger Hessian outliers]]

![[Negative eigenvalues remain at the end of training, far smaller than the outliers]]

## Explanations

Two explanations on this page are more than attributions: the attribution of the outliers to one of the two terms of the [[Generalized Gauss-Newton decomposition]] of the Hessian ([[papyan2018full]]), and a rank argument on the same decomposition ([[sagun2017empirical]]) which expects the number of non-trivial directions to be of the order of the number of classes.

[[papyan2018full]] computes the spectrum of each of the two terms and of the Hessian at the same point, and reports that the outliers of the Hessian appear in the second-moment term and not in the term with the second derivative of the model output, while most of the energy of the bulk is in the latter. The bulk of the second-moment term has a further structure of its own, and [[papyan2019measurements]] says where its outliers come from: the matrix is a second moment matrix and not a covariance, so the means of its columns matter; those means fall into clusters, one per class, and the eigenvalues of the Gram matrix of the cluster means approximate the top outliers.

![[Spectrum of the second moment matrix of a trained network has outliers and two bulks]]

![[Top outliers of the second moment matrix come from the class cluster means]]

The distribution of the bulk inside the second-moment matrix is not derived from any assumption of [[Random matrix theory]]. [[papyan2018full]] fits a power law to the spectrum of the term with the second derivative of the model output and reports that it is not a [[Marchenko-Pastur law]] and not Wigner's semicircle law. [[sagun2017empirical]] notes, without computing, that if the gradient factors were uncorrelated the eigenvalues of the second-moment term would follow a Marchenko-Pastur law in the limit of many parameters and many examples, and it records that this assumption is limiting.

The link between the outliers and the speed of optimization is argued by [[ghorbani2019investigation]] rather than measured on a trained network. Its account is that a gradient with almost no component in the flat directions makes little progress along them, and it proves the corresponding statement for one step of stochastic gradient descent on a quadratic loss, where the squared update along an eigenvector grows as the square of the ratio of its eigenvalue to the largest one. The theorem is about a linear iteration on a quadratic and not about a network.

## How robust is it?

The bulk-and-outliers structure is reported across data sets, architectures and sample sizes, but every part of it is measured, not proved, and the measurements are of estimates.

- **Scale.** The structure was seen at two very different scales: on networks of a few thousand parameters where the Hessian is computed exactly ([[sagun2017empirical]]) and on a 28-million-parameter network where it is estimated ([[papyan2018full]]). [[ghorbani2019investigation]] reaches an ImageNet-scale network with an estimator validated to $10^{-14}$ on a model of 15,910 parameters.
- **The count of outliers.** [[sagun2016eigenvalues]] does not count the outliers against the number of classes; it reports two isolated eigenvalues on two Gaussian blobs in the plane and says that growing the network adds only to the concentration at zero. [[sagun2017empirical]] counts them and finds the count exact in the experiment of its Figure 2, while the counts in the nineteen rows of its Table 1 equal it under some of its three cutoff rules and not under others. [[papyan2018full]] finds it hedged as "arguably" on real images. The deflation that locates the outliers takes the number $C$ of classes as an input.
- **Batch normalization.** The outliers are not a feature of every trained network ([[Batch normalisation keeps the Hessian free of large outliers]]). The papers that measure the spectrum of a trained classifier train their networks with dropout replaced by batch normalization ([[papyan2018full]], Appendix C.3; [[papyan2019measurements]], Section 5.1); the networks without it in those of [[ghorbani2019investigation]] had it removed on purpose, by that paper's own ablation.
- **Point of the run.** [[ghorbani2019investigation]] tracks the spectrum from initialization to the end and finds the outliers appear early and stay; [[sagun2017empirical]] and [[papyan2018full]] measure at the end of training. The two bulks of the second-moment term also move with the epoch and with the sample size ([[Spectrum of the second moment matrix of a trained network has outliers and two bulks]]).
- **What the sources do not report.** None of them states a theorem. [[papyan2018full]] is a preprint, and each of its attributions is read off one figure for one network and one sample size. [[ghorbani2019investigation]] says it cannot conclusively prove or refute a hypothesis in the space it has.

## What is not understood

No paper on this page derives the two-part structure from the training objective of a network that learns its own features. The accounts that exist are an attribution of the outliers to one term of a decomposition, a rank argument on that term, and a measurement of the means of its columns; none of them predicts the number of outliers or their size for a given data set and architecture.

The distribution of the bulk is the sharpest open point. [[papyan2018full]] reports a power law for the spectrum of $H$, the term with the second derivative of the model output, where the random matrix assumptions of the earlier analytical work take a bulk to be Marchenko-Pastur, and does not explain the power law. [[sagun2017empirical]] records that the random matrix calculation would need the inputs to be independent, and that extensions to correlated data are unavailable to the best of its knowledge.

The relation between the spectrum and generalization is not settled by any of these sources. [[papyan2018full]] lists it as a motivation for studying the spectrum and does not test it; [[ghorbani2019investigation]] reports that two almost identical networks with almost the same largest eigenvalue train at very different speeds, which is evidence against reading the largest eigenvalue alone as the difficulty of the problem.

Whether the outliers of the Hessian and those of the second-moment matrix are the same eigenvalues at every point of training is not measured. [[papyan2018full]] compares them at the end of training for one network and sample size per figure; [[papyan2019measurements]] tracks the outliers of the second-moment matrix across epochs and sample sizes but not alongside those of the Hessian.

## See also

- [[Sharpness]], for the largest eigenvalue of the Hessian as a measure of curvature.
- [[Edge of stability]], for what the largest eigenvalue does under full-batch gradient descent.
- [[Loss landscape]], for the geometry that the spectrum describes.
- [[Neural collapse]], for the per-class structure of the last layer that the cluster means of [[papyan2019measurements]] resemble.
