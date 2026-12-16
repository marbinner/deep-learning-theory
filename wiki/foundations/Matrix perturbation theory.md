---
type: foundation
summary: "How the eigenvalues and eigenvectors of a matrix move when the matrix is perturbed."
home: "[[Foundations]]"
prerequisites: ["[[Singular value decomposition]]"]
review: draft
---

> [!claim]
> The eigenvalues of a matrix move at most as far as the size of the perturbation, and the eigenvectors move at most as far as the perturbation over the eigen-gap: the Davis–Kahan bound holds under a positive population gap, and it is tight up to small constants. A small perturbation of a matrix with well-separated eigenvalues barely changes its eigenvectors.

**Matrix perturbation theory** is the study of how the eigenvalues and eigenvectors of a matrix change when the matrix is changed a little. The question is the one every statistical procedure built on an eigendecomposition asks: a sample covariance is close to the population covariance it estimates, so how close are their eigenvectors — and under what condition? The condition is an eigen-gap: the perturbation is small against the separation of the eigenvalues around the block of interest. The theory is classical: Davis and Kahan's $\sin\theta$ theorem of 1970 is what applied papers cite (their paper also contains a $\sin 2\theta$ theorem that needs only a population gap), and Yu, Wang and Samworth's 2015 variant is the form this wiki uses, because its only condition is on the population matrix, where Theorem 1 asks a gap between the population block and the sample eigenvalues immediately outside it.

## Definition

A matrix perturbation is a pair of symmetric matrices, the matrix whose eigenvectors are to be recovered and its perturbed version, with their eigenvalues ordered decreasingly:

![[Symmetric matrix perturbation setting]]

The distance between the eigenvectors of the two matrices is measured by the [[Principal angles between subspaces]] of their eigenspaces: the angles between the column spaces of the two orthonormal frames, read from the singular values of their inner-product matrix. The norm of the sines of these angles is zero exactly when the two eigenspaces coincide. The condition under which a perturbation moves the eigenvectors little is an [[Eigenvalue gap]]: a positive separation of the block of eigenvalues from the rest of the spectrum, on the population matrix alone.

## Facts used in this wiki

**The eigenvalues move at most as far as the perturbation.** Weyl's inequality says each eigenvalue of the sum of two symmetric matrices differs from the matching eigenvalue of the first by at most the operator norm of the perturbation, so an eigen-gap cannot close under a small perturbation.

![[Weyl's inequality]]

**The eigenvectors move at most as far as the perturbation over the gap.** The Davis–Kahan bound with a population eigen-gap says the sines of the principal angles between the eigenspaces of a block are at most twice the perturbation, in the smaller of the operator and Frobenius norms, over the eigen-gap; the same quantity bounds the distance of the two eigenspaces up to a rotation, and the constants are sharp: a diagonal example reaches the second bound up to a factor that goes to one, and a two-by-two rotation shows both bounds are tight up to constants even when the two eigenspaces are close. In the single-index case the bound is on the sine of the angle between the two eigenvectors, and it transfers to their distance.

![[The Davis-Kahan bound with a population eigen-gap]]

![[A diagonal example shows the constants of the bound are sharp]]

## Where it is used

- The [[Spiked covariance model]] is the model in which the question is asked: the sample covariance $X^\top X / n$ is the perturbed matrix, the population covariance the matrix whose eigenvectors are to be recovered, and the spike directions the population eigenvectors. The bounds are applied by first bounding the size of the perturbation $\hat\Sigma - \Sigma$ and then reading off a bound on the eigenvectors.
- The BBP threshold results of [[The sample eigenvalue of a spike leaves the bulk above the BBP threshold]] and [[The sample eigenvector of a spike aligns with its direction only above the BBP threshold]] are the asymptotic form of the same question: above the threshold the sample eigenvector keeps a positive overlap with the spike, below it the overlap vanishes. The Davis–Kahan bounds are the finite-sample, worst-case counterpart: they say how much overlap a given perturbation allows, without any limit. The comparison is this wiki's own: the source of the bounds states no limit theorem and names no threshold.
- The leading eigenvector of a covariance matrix, estimated from a sample by its sample counterpart, is close to the population one when the leading eigenvalue is separated from the rest of the spectrum: the Davis–Kahan bound is the finite-sample statement of this, and the spiked-covariance results above are its asymptotic counterpart. This comparison, too, is the wiki's own.
- The [[Marchenko-Pastur law]] is the spectrum of the unperturbed noise: when the population covariance is the identity, the sample covariance fills an interval, and the spike results above are read against that bulk. This too is the wiki's own connection: the source of the Davis–Kahan bounds states no bulk and names no law of it.
- [[Random matrix theory]] is the framework that studies the limits of such spectra; perturbation theory is the tool it uses when a low-rank signal is added to noise.