---
type: concept
summary: A fixed convolutional architecture that cascades wavelet convolutions and modulus nonlinearities and averages with a low-pass window, giving a representation that is translation invariant at large scale and stable to deformations.
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A scattering transform is a convolutional network whose filters are fixed wavelets: it alternates wavelet convolutions with a pointwise modulus and averages with a low-pass window, so that its representation preserves the signal energy, becomes translation invariant as the window grows and is stable to deformations. On MNIST with at most 5,000 training images it classifies better than the convolutional network whose errors the paper reports in Table IV.

The **scattering transform** is a representation of a signal built by a cascade of wavelet convolutions, modulus nonlinearities and local averaging. Its filters are chosen — dilated and rotated copies of one wavelet — and never learned, so the representation is a fixed convolutional architecture rather than a trained one. [[mallat2012group]] defines the transform and proves its energy conservation, its translation invariance in the limit of a large averaging window, and its stability to deformations; [[bruna2013invariant]] develops the two-dimensional image form, relates its first layer to SIFT descriptors, and measures it on handwritten digits and textures. The construction sits between the wavelet transform, which is translation covariant but not invariant, and a trained convolutional network, which learns its filters. The theory says what the fixed cascade computes; it does not say that a trained network computes the same thing.

## Intuition

A wavelet transform is covariant with translations, not invariant: translate the signal and every wavelet coefficient translates with it. Averaging the coefficients over the whole signal would give an invariant, but the wavelet coefficients have zero mean, so their average vanishes. Something must first turn the oscillating wavelet coefficients into a non-negative, slowly varying quantity, and the pointwise modulus does that: it removes the phase and leaves a lower-frequency envelope. Averaging the envelope with a low-pass window then gives a representation that changes little when the signal is translated by much less than the window ([[bruna2013invariant]], Section II-B).

The average throws away the high frequencies of the envelope, and with them information that distinguishes signals. The scattering transform recovers that information by repeating the same operation on the envelope: it computes wavelet coefficients of the modulus, takes their modulus, and averages again. Each layer therefore sees what the previous average removed. The first layer of coefficients is a local average of wavelet moduli, close to a SIFT-type descriptor; the second layer adds coefficients that depend on the interference between frequency components inside one wavelet band, and those coefficients are what distinguishes two images that have the same first-order scattering coefficients ([[mallat2012group]], Section 2.2; [[bruna2013invariant]], Section III-A and Figure 4).

## The smallest model that shows it

Take a signal that is the sum of two sinusoids whose frequencies lie in the band of one wavelet, one of them weaker than the other. After the wavelet convolution the two components are still there, and after the modulus their sum produces a beat at the difference of the two frequencies, which is lower than either frequency and lies in the band of a coarser wavelet. The next layer of the scattering transform detects that beat, and its coefficient depends on the amplitude of the weaker sinusoid. A first-order coefficient, which is an average of the modulus at the finer scale, does not separate the two amplitudes in the same way ([[mallat2012group]], Section 2.2).

This is the mechanism that the construction uses at every order. The modulus moves energy from the frequency band of a wavelet towards lower frequencies, where the next wavelet can analyse it, and the averaging window collects what has reached the lowest frequencies. The process stops being informative after a few layers because the energy carried by the higher-order paths becomes small; the source proves that it tends to zero with the path length and observes that in natural images it is below one percent from the third order on ([[mallat2012group]], Theorem 2.6; [[bruna2013invariant]], Table I).

## Formal statement

The transform is defined for a signal and a family of wavelets, and its properties are proved for wavelets whose weighted squared Fourier moduli are bounded below on every annulus (condition (30)), under the additional Littlewood–Paley equality (9) for the energy and translation-invariance theorems.

![[Scattering transform (definition)]]

The properties below hold for an admissible wavelet family. The energy and translation-invariance theorems also require the wavelet transform to be unitary, i.e. the Littlewood–Paley equality (9), which is what makes the cascade preserve the norm.

![[Admissible scattering wavelet]]

![[Unitary scattering wavelet filter bank]]

The first property is conservation of energy: the coefficients of all orders together carry exactly the energy of the signal, and the coefficients of a fixed order carry less and less as the order grows.

![[Energy conservation of the scattering transform]]

Conservation of energy says that the total energy of the coefficients equals the energy of the signal, not that the signal is recovered: the scattering transform is not exactly invertible ([[bruna2013invariant]], Section II-C). The representation is a family of coefficients indexed by frequency paths, not a single invariant. The averaging window turns it into a local invariant, and the next theorem says that it becomes a global one as the window grows.

![[Scattering transform is translation invariant in the limit of a large window]]

Translation invariance alone would not distinguish a representation that is useful for classification from one that is not: a Fourier modulus is translation invariant too, and the source explains that it is unstable to small deformations at high frequencies ([[bruna2013invariant]], Section II-A). The stability theorem is the property that separates the two.

![[Scattering transform is stable to deformations]]

The three theorems are statements about a fixed deterministic signal. None of them mentions a distribution of signals, a classifier, a training algorithm or a network whose filters are learned.

## Evidence and limits

The empirical case for the transform is classification with a simple classifier on top of the fixed representation. On MNIST, with few training images, the scattering representation followed by an affine PCA classifier has a lower test error than the convolutional network whose errors the paper reports in Table IV:

![[Scattering classification beats a convolutional network on MNIST with few training samples]]

The paper also reports texture discrimination and a Gaussian kernel SVM on the same representation, reaching 0.43% error on MNIST at the full training set ([[bruna2013invariant]], Section IV-B and Table IV). The comparison with the trained network turns the other way as the training set grows: above 5,000 images the network has the lower error in the same table, and at 60,000 images the errors are 0.7% for the scattering PCA classifier and 0.53% for the network.

The limits are those of the setting. The theorems are proved for an admissible wavelet family and for signals in a function space; the paper computes the transform on discrete images for the experiments, which are on handwritten digits and textures at the scales and with the classifiers of the paper. The paper does not show that a trained convolutional network implements a scattering transform, nor that the transform is sufficient for a task with variability that no finite group generates; its conclusion says that such variability has to be handled by learning or by unsupervised optimisation of the representation. The numbers of the empirical result are the paper's, measured on its training-set sizes and its fixed test set; the statement is about the ordering below 5,000 training images, and the paper reports the network with the lower error above that size.

## Relation to other ideas

The transform is a convolutional architecture with the filters fixed, so its closest relative is the [[Convolutional networks|convolutional network]]: both compose convolutions with a pointwise nonlinearity and a pooling operation, and the scattering transform replaces the learned kernels by wavelets and the pooling by the modulus followed by averaging. The first layer of the scattering transform is a SIFT-type descriptor, and the source presents the later layers as the part that supplies the information lost by the first average. The invariances that a convolutional architecture encodes are the subject of the planned page [[Inductive bias of convolution]].

The construction extends beyond translations. [[mallat2012group]] defines scattering on a compact Lie group and combines a translation scattering with a rotation scattering to obtain a representation invariant to both translation and rotation, still stable to deformations. The scattering transform is also a fixed feature map followed by a simple classifier (an affine-space quadratic discriminant or an RBF-kernel SVM), so its empirical results are a baseline for what a trained network adds: [[bruna2013invariant]] reports that the fixed representation is competitive at small training sets and that the trained network takes the lead as more labels become available (Table IV).

What is open is the passage from the fixed transform to a learned network. The theorems describe the cascade exactly, but they do not say how many layers a task needs, which wavelets are best for a given data distribution, or when learning the filters helps; the papers do not answer those questions.
