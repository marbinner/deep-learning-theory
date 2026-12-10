---
type: result
summary: On CIFAR-100, temperature scaling lowers the expected calibration error of a 110-layer ResNet from 16.53% to 1.26%, below every other post-processing method the source compares.
rigor: empirical
provenance: published
source: "[[guo2017calibration]]"
locator: "Section 5 and Table 1"
assumes: ["[[CIFAR-100]]", "[[Temperature scaling]]", "[[Training, validation and test sets drawn from the same distribution]]"]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Expected calibration error]]"]
unreported: [initialization, objective, regime]
about: ["[[Calibration]]"]
review: draft
---

On CIFAR-100, the [[Expected calibration error]] of a 110-layer residual network with 15 bins falls from $16.53\%$ before calibration to $1.26\%$ after [[Temperature scaling]]. In the same experiment histogram binning reaches $2.66\%$, isotonic regression $4.99\%$, Bayesian binning into quantiles $5.46\%$, vector scaling $1.32\%$ and matrix scaling $25.49\%$, so temperature scaling is the best calibrated of the methods compared, and it leaves the predicted class of every input unchanged.

## Method

The measurement is the expected calibration error with 15 equal-width bins on the CIFAR-100 test set, for a 110-layer ResNet before calibration and after each post-processing method of the source. Every method is fitted on a validation set drawn from the same distribution as the test set, and the temperature is the single scalar that minimizes the negative log likelihood of the validation labels. The table of the source (Table 1) reports the numbers above; the source's own figures for other architectures and datasets are in the same table.

## Remarks

- The order of the methods is not the same on every dataset of the source: on CIFAR-10 with a 110-layer ResNet, for example, histogram binning reaches a lower error than temperature scaling ($0.58\%$ against $0.83\%$), and the source says that temperature scaling outperforms the other methods on its vision tasks, although its own Table 1 has a vision row where histogram binning reaches a lower error.
- The source reports that a vector scaling solution has nearly constant entries, so its fitted transformation is close to a single temperature; the source reads this as the miscalibration being low dimensional.
- The number is one experiment on one dataset and one architecture; it is not a bound, and the calibration of the rescaled network is measured on data from the same distribution as the validation set.
- This finding is reported in the table of the source and in no single passage of its text, so the note keeps no quote block; the locator names the table.
