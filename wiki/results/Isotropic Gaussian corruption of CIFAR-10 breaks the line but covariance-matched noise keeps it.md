---
type: result
summary: Isotropic Gaussian noise on the CIFAR-10 test set gives a weak correlation with in-distribution accuracy (R² = 0.44), while Gaussian noise with the same covariance as CIFAR-10 gives a much better one (R² = 0.93).
rigor: empirical
provenance: published
source: "[[miller2021accuracy]]"
locator: "Section 4.2 and Figure 4"
assumes: ["[[CIFAR-10]]"]
about: ["[[Accuracy on the line]]", "[[Distribution shift]]"]
models: []
architectures: []
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Of the nineteen synthetic corruptions of the CIFAR-10 test set in CIFAR-10-C, the mathematically simplest — isotropic Gaussian noise — is among the corruptions with the worst in-distribution–out-of-distribution correlation, $R^2 = 0.44$ of the linear fit in the probit domain. Adding Gaussian noise drawn with the same covariance as the CIFAR-10 data instead raises the correlation substantially, to $R^2 = 0.93$, for the same collection of models. The source reads this as consistent with its Gaussian model of Section 7, which predicts a linear trend when the in-distribution and out-of-distribution covariances are the same up to a constant scaling factor, and a breakdown when the shift changes the covariance in direction.

```quote
Figure 4, we compare adding
isotropic Gaussian noise to the CIFAR-10 test set versus adding Gaussian
noise with the same covariance as data examples from CIFAR-10 . We find
that when the OOD covariance matches the ID covariance the linear fit is
substantially better ($R^{2}=0.93$ vs. $R^{2}=0.44$). This finding is
consistent with the theoretical model we propose and discuss in
Section 7.
```

## Remarks

- The same contrast appears in the theoretical model: with a non-scalar signal covariance, additive isotropic noise breaks the linear trend, while a shift that scales a non-scalar covariance by a scalar keeps it (Section 7.2 of the source).
- Fog and brightness corruptions of CIFAR-10-C do show linear trends ($R^2 = 0.990$ and $0.940$, Table 1 of the source); the complete list of the nineteen corruptions and their $R^2$ values is in its Appendix C.2.
- The corruptions display a more linear trend on ImageNet-C than on CIFAR-10-C, which the source leaves as a future direction (Appendix C.2).