---
type: result
summary: On CIFAR-100-LT with imbalance factor 200, calibrating per-class margins after standard training improves tail-class accuracy and balances average margins and logits across classes.
rigor: empirical
provenance: published
source: "[[wang2022margin]]"
locator: "Section 4.4"
assumes: ["[[Long-tailed training class frequencies]]", "[[Balanced test distribution]]"]
unreported: [initialization]
about: ["[[Margins under class imbalance]]"]
review: draft
---

On CIFAR-100-LT with imbalance factor 200, applying the margin calibration MARC after standard training raises the accuracy of tail classes and makes the average margins and logits more balanced across classes, while head-class accuracy is not severely affected. The source reports that before calibration the head classes have much larger margins and logits than the tail classes, and that after calibration the margins and logits are more balanced.

```quote
As we can see in Figure 3 and 3, after our margin calibration method, the performance on tail classes is improved while that on head classes is not severely affected. More intuitively, Figure 5 shows the class-wise performance. The accuracy of the tail class is much higher than that of the head class. The performance degradation on head classes may be caused by the false positive predictions on head classes, i.e., the standard training method tends to classify tail classes as head classes, resulting in high accuracy on the head classes. The bad performance on tail classes when using standard training also proves this. In addition, the overall accuracy and F1-score show that MARC alleviates the uncalibrated prediction problem.
```

## Remarks

MARC freezes the feature extractor and classifier head after standard training and learns a class-specific affine calibration of the geometric margin, with $2K$ parameters. The source reports the improvement on CIFAR-100-LT and more balanced margins and logits on ImageNet-LT; it does not report a frequency sweep or a test of which margin-distribution statistic predicts the tail error.
