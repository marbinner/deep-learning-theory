---
type: result
summary: On MNIST, with at most 5,000 training images, a scattering representation followed by an affine PCA classifier has a lower test error than the convolutional network whose errors the paper reports.
rigor: empirical
provenance: published
source: "[[bruna2013invariant]]"
locator: "Section IV-B, Table IV"
assumes: ["[[MNIST]]", "[[Scattering transform (definition)]]", "[[Affine PCA classifier]]"]
unreported: ["initialization", "objective"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On [[MNIST]], with at most $5\cdot10^3$ training images, the [[Scattering transform (definition)|scattering transform]] computed with a Morlet wavelet and followed by an [[Affine PCA classifier|affine PCA classifier]] has a lower test error than the convolutional network whose errors the paper reports in Table IV, which learns all its filters by back-propagation. The comparison is made at the training-set sizes $300$, $1{,}000$, $2{,}000$, $5{,}000$, $10{,}000$, $20{,}000$, $40{,}000$ and $60{,}000$, with the same test set. At $300$ images the scattering classifier errs on 4.7% of the test set and the convolutional network on 7.18%; at $5{,}000$ images the errors are 1.03% and 1.52%.

```quote
Table IV also shows that below $5\cdot\,10^{3}$ training samples, the scattering PCA classifier improves results of a deep-learning convolutional networks, which learns all filter coefficients with a back-propagation algorithm [18]. As more training samples are available, the flexibility of the SVM classifier brings an improvement over the more rigid affine classifier, yielding a $0.43\%$ error rate on the original dataset, thus improving upon previous state of the art methods.
```

## Method

The experiments use the MNIST training set at the eight sizes listed, and the fixed MNIST test set. The scattering transform uses a Morlet wavelet with the Gaussian window of the paper, at most two layers of coefficients, and the reduced cosine representation that keeps the lower-frequency half of the coefficients; the scale of the averaging window is $2^J=8$, chosen by cross-validation. The classifier is the affine PCA classifier, with the number of principal directions chosen by cross-validation. The comparison is with the convolutional network whose errors the paper reports in the same table.

## Remarks

- The paper reports the same experiment for a Gaussian kernel SVM on the scattering representation, which reaches 0.43% error at the full training set; that classifier is not the affine PCA classifier of this statement.
- The finding is about the ordering of the two errors at small training sets. Above $5{,}000$ images the paper reports that the convolutional network has the lower error, and at $60{,}000$ images the two are close (0.7% for scattering PCA and 0.53% for the network).
- The source does not report an initialization or a training objective for the affine PCA classifier, which is fitted in closed form.
