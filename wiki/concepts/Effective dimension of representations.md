---
type: concept
summary: "How many directions a representation uses, measured by the decay of its spectrum, and what that predicts about robustness and transfer."
home: "[[Feature learning]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The spectra of trained networks' representations and Hessians decay fast enough that a few directions carry nearly all of the variance or the curvature, and the number of those directions — read off the spectrum by the participation ratio, the effective rank or the effective dimensionality — is of the order of ten in layers of thousands of neurons, tracks adversarial robustness across trained models, and sets how much a downstream task must learn from its own data.

**Effective dimension of representations** is the family of quantities that count the directions a trained model actually uses, as opposed to the dimensions of the spaces it is written in. A layer of $m$ neurons produces activations in $\mathbb{R}^m$, but the covariance of those activations across a dataset can have a spectrum that decays so fast that only a few directions carry variance; the Hessian of the loss of a $p$-parameter model has a spectrum with a few directions of large curvature and the rest near zero. The name "effective dimension" covers all the ways of reading a number off such a spectrum: the [[Participation ratio (definition)|participation ratio]] and the [[Effective rank of a covariance|effective ranks]] read the decay of a covariance spectrum, the [[Effective dimensionality of a symmetric matrix (definition)|effective dimensionality]] reads the Hessian against a threshold, and the [[Effective rank of a matrix (definition)|effective rank]] reads the singular values of a weight matrix. The quantities are not the same number and not interchangeable, but they answer the same question — how many dimensions does this model or representation really use — and the answers agree in order of magnitude: far below the ambient dimension, and far below the parameter count.

The question sits between two measurements the wiki already has. The [[Intrinsic dimension|intrinsic dimension]] of a representation is estimated from distances between points and counts the dimensions of the manifold they lie on; the effective dimension counts the directions the second moments of the same points occupy. Each family of measurements comes out low on its own object: the distance-based estimates report representation manifolds of the order of ten dimensions ([[recanatesi2019dimensionality]], [[ansuini2019intrinsic]]), and the spectral estimates report Hessians with few directions of large curvature ([[khachaturov2024complexity]], [[maddox2020rethinking]]). Each is an estimate, and each has an estimator attached. What the effective-dimension quantities add is a use: [[khachaturov2024complexity]] report that across trained classifiers the effective dimensionality of the Hessian predicts robustness to adversarial attacks, and [[njaradi2026optimal]] show in a solvable model that the size of the representation sets how well a downstream task generalises. [[recanatesi2019dimensionality]] give the mechanism on the representation side: a regularizer induced by the noise of stochastic gradient descent compresses the directions of the representation that the task does not need.

## Intuition

A spectrum is a list of variances or curviances in decreasing order. The rank counts how many entries are positive, which is almost never the useful question: one direction with variance one and one thousand directions with variance $10^{-6}$ have rank one thousand and one thousand and one. The effective-dimension quantities instead weight the entries by how much they carry. The participation ratio $\gamma = (\sum_i \nu_i)^2 / \sum_i \nu_i^2$ gives full weight to the directions with the largest eigenvalues and moves only by $O(\varepsilon)$ when an eigenvalue of size $\varepsilon$ is added, where the rank jumps by one ([[Participation ratio (definition)]]. The effective dimensionality $N_z$ of a symmetric matrix sums $\nu_i/(\nu_i + z)$, so an eigenvalue much larger than the constant $z$ contributes about one and one much smaller contributes about none ([[Effective dimensionality of a symmetric matrix (definition)]]). The effective rank of a matrix is the spectral entropy of its normalized singular values, which weights the small directions logarithmically ([[Effective rank of a matrix (definition)]]).

All three agree when the spectrum is flat and then truncated — the case they were designed for — and disagree on spectra in between; no one of them is "the" dimension. What they share is the reading: a decaying spectrum means the object is well approximated by a few of its directions, and the number of those directions is the effective dimension. Training produces such spectra. The representations of trained classifiers have been measured to have intrinsic dimensionality of the order of ten against thousands of neurons per layer, expanding in the early layers and compressing in the final ones ([[recanatesi2019dimensionality]], Sections 3 and 6; the same profile is measured with a distance-based estimator in [[The intrinsic dimension of representations rises and then falls with depth]]), and the Hessian of a trained model has a few large eigenvalues above a bulk near zero ([[maddox2020rethinking]], Section 2.3).

> [!notation]
> - $\gamma$ — the participation ratio: the squared sum of the eigenvalues over the sum of their squares.
> - $\nu_i$ — the $i$-th largest eigenvalue of the covariance $\Sigma$ of the note that uses it, or of the Hessian $H$ where the note is about the Hessian.
> - $N_z$ — the effective dimensionality of a symmetric matrix with respect to the regularization constant $z$.
> - $z$ — the regularization constant against which the eigenvalues are compared: in the source's Bayesian reading, the inverse prior variance.
> - $\alpha$ — the fraction of dimensions kept, $m/p$.
> - $\varepsilon$ — the size of the added eigenvalue in the comparison with the rank.

## The smallest model that shows it

The smallest model in which the effective dimension is exact is the spiked covariance: inputs from $\mathcal{N}(0, I_p + (\lambda - 1) u u^\top)$, whose population covariance has one eigenvalue $\lambda$ above $1$ and $p-1$ equal to $1$. Its effective dimensionality with $z = 1$ is $N_1 = \lambda/(\lambda+1) + (p-1)/(1+\lambda)$, which counts the spike and, however small $\lambda$ is, grows with $p$ until the sample size reaches the spike. In the two-stage model of [[njaradi2026optimal]] — PCA on unlabelled samples from one spiked covariance, linear regression on labelled samples from another — the errors are exact functions of the retained fraction $m/p$, and the optimal fraction is computable: maximal compression when the pretraining data is abundant and the downstream data scarce.

On the parameter side, the smallest model is Bayesian linear regression: the posterior of the parameters contracts from the prior exactly along the directions the data span, and keeps the prior variance in the remaining directions ([[A linear model with more parameters than samples has an undetermined subspace]]). The effective dimensionality of the Hessian counts those determined directions, and the source reads the gap in the Hessian eigenspectrum as the signature of the split ([[maddox2020rethinking]], Section 2.3).

## Formal statement

The three quantities are defined as notes of their own, each with the passage in which its source states it.

![[Participation ratio (definition)]]

![[Effective dimensionality of a symmetric matrix (definition)]]

![[Effective rank of a covariance]]

What the quantities do, as results of their sources:

![[The participation ratio estimated from a finite sample is bounded by the sample sizes]]

![[A linear model with more parameters than samples has an undetermined subspace]]

![[Models with lower Hessian effective dimensionality are more adversarially robust]]

![[In a two-stage model the optimal representation size is set by the availability of pretraining and downstream data]]

![[Additional unlabelled data can buy more downstream generalisation than additional labelled samples]]

## Evidence and limits

The measurements are of three kinds, and each has its own limit.

The representation-side measurements are estimates on trained networks. [[recanatesi2019dimensionality]] estimate the intrinsic dimensionality of the activation manifolds of a DeepNet on Fashion-MNIST and a ResNet on CIFAR-10 with local and global estimators, and report that the paper's own linear methods such as PCA "largely overestimat[e] the dataset dimensionality" (Section 2); the paper says that formal theoretical links between the dimensionality of representations and generalization "have not been explicitly established" (Section 5). [[ansuini2019intrinsic]] measure the same profile with the TwoNN estimator on ImageNet networks; the paper notes that above an intrinsic dimension of about $20$ on finite samples TwoNN moderately underestimates the true value, so the reported values there are lower bounds (Section 2). A finite sample biases the participation-ratio estimate: [[chun2025estimating]] derive, under stated assumptions, an approximate harmonic law for the naive participation ratio of a finite sample — its inverse expectation is approximately the sum of the inverses of the two sample sizes and the true ratio — so an estimate from $n$ stimuli and $p$ neurons cannot exceed of order $\min(n, p)$ however large the true dimension is ([[The participation ratio estimated from a finite sample is bounded by the sample sizes]]), and the source builds a bias-corrected estimator that removes the sample-size bias, at the cost of a small residual bias of its own.

The parameter-side measurement is a correlation, not a cause. [[khachaturov2024complexity]] compute the effective dimensionality of the Hessian on the test data of ResNet, ShuffleNetV2, YOLOv8, MobileNetV2, RepVGG and VGG models trained on ImageNet and CIFAR, and report a near-linear inverse relationship with robustness under AutoAttack, PGD and Gaussian noise; the paper states that the results "do not establish a direct causal relationship between effective dimensionality and adversarial robustness", with outliers on ResNet on ImageNet and VGG on CIFAR, and that larger models were not tested (Section 5.1). The quantity itself is not invariant to reparameterization: the source compares only models of the same parameterization ([[maddox2020rethinking]], Section 2.5), and its eigenspectrum is computed with a finite number of Lanczos steps, which the source notes biases the estimate by leaving out the small eigenvalues (Appendix G).

The model-side results give exact error expressions but approximate phase boundaries, and they are in an idealized setting. The two-stage model of [[njaradi2026optimal]] is PCA plus ridgeless regression on Gaussian spiked data in the proportional limit; its phase transitions are approximate (Corollaries 1 and 2 compare the error at the endpoints $\alpha = 0$ and $\alpha = 1$), and the source validates the phenomenology in autoencoders and linear probing of pretrained transformers rather than deriving it there. The compression analysis of [[recanatesi2019dimensionality]] is for a two-layer network with Gaussian noise added to the readout weights as a model of SGD noise; the extension to deep networks is a hypothesis supported by simulations.

What this page does not claim: that the effective dimension is a single well-defined number, that a low effective dimension causes good robustness or good transfer, or that the spectral estimates agree with the distance-based intrinsic dimension. The three quantities on this page and the intrinsic dimension are four readings of one intuition, and the numbers they produce on the same object differ.

## Relation to other ideas

- **[[Intrinsic dimension]]** is the distance-based reading of the same intuition: the dimension of the manifold the points lie on, estimated from nearest-neighbour distances rather than from a spectrum. Its page keeps apart the dimension of data and representations from the dimension of an objective landscape; the effective-dimension quantities of this page are a third family, read off second moments.
- **[[Low-rank bias]]** is the observation that depth pushes networks towards low effective rank, at initialization and after training. It is about the tendency of the spectrum; this page is about reading a number off the spectrum once it has decayed.
- **[[Dimensional collapse]]** is the extreme case in self-supervised learning, where the embedding covariance loses rank altogether: the participation ratio of a collapsed representation is of order one. The phenomenon page gives the mechanisms; the quantities here measure how far a representation has gone.
- **[[Superposition]]** is the opposite pressure: networks represent more features than they have dimensions by packing them into almost-orthogonal directions, which keeps the spectrum of the representation from decaying as fast as the layer count would suggest.
- **[[Information bottleneck]]** is the proposal that layers compress away input information irrelevant to the label. The compression analysis of [[recanatesi2019dimensionality]] — the SGD-induced regularizer that shrinks the components of the representation orthogonal to the readout — is a mechanism for that compression in the language of this page.
- **[[Adversarial examples]]** are the phenomenon the effective dimensionality of the Hessian is proposed to predict: within a family of trained classifiers, the ones with lower effective dimensionality resist the attacks better ([[Models with lower Hessian effective dimensionality are more adversarially robust]]).
- **[[Manifold capacity]]** measures a representation by how many object manifolds a linear readout can separate; it is a capacity reading of the same object that the spectral readings of this page count.
- **[[Representation learning for transfer]]** is the setting in which the representation size matters most: [[njaradi2026optimal]] compute the optimal size of the pretrained representation for a downstream linear task, and find that compression pays exactly when the downstream data is scarce and the pretraining data abundant.

The page has no figure of its own; each statement it embeds can draw its own formula in a `figure` block, as rule 11 of the contributing guide allows.