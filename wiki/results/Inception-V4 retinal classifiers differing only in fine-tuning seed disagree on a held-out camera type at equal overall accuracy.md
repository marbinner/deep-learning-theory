---
type: result
summary: "Ten Inception-V4 diabetic retinopathy classifiers differing only in fine-tuning seed disagree widely on a held-out camera type — the ensemble's AUC variability there exceeds that on the standard test set — with different calibration there."
rigor: empirical
provenance: published
source: "[[damour2020underspecification]]"
locator: "Section 6.1 and Figures 6 and 7"
assumes: []
architectures: ["[[Convolutional networks]]"]
shows: ["[[Underspecification]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

The source trains 10 diabetic retinopathy classifiers on an [[ImageNet]]-pre-trained Inception-V4 backbone, fine-tuned on de-identified retrospective fundus images, differing only in the random initialization of the fine-tuning stage. Measured in area under the curve, the ensemble's variability on a camera type that the training never saw is larger than its variability on the standard test set, both in aggregate and compared to most training camera types; a two-sample z-test of the two standard deviations gives a one-sided p-value of $0.007$ (held-out $n = 287$ against standard $n = 3712$, jackknife standard errors), which the source offers to establish that the larger variability is not a sample-size artefact. The models also differ systematically in ways the standard test set does not reveal: two members with nearly identical calibration curves on the training camera types have qualitatively different calibration curves on the held-out one.

```quote
Here, we show that the performance of predictors produced by this model is sensitive to underspecification. Specifically, we construct an ensemble of 10 models that differ only in random initialization at the fine-tuning stage. We evaluate these models on stress tests predicting DR using camera type images not encountered during training. [...] Measuring accuracy in terms of AUC, variability in AUC on the held-out camera type is larger than that in the standard test set, both in aggregate, and compared to most strata of camera types in the training set. [...] The models have similar calibration curves for the cameras encountered during training, but have markedly different calibration curves for the held-out camera type. This suggests that these predictors process images in systematically different ways that only become apparent when evaluated on the held-out camera type.
```

The models' accuracy is measured in AUC, the area under the receiver operating characteristic curve, throughout.

## Method

Empirical. The source fine-tunes an Inception-V4 backbone, pre-trained on ImageNet, 10 times on de-identified retrospective fundus images from EyePACS in the United States and from eye hospitals in India, with the fine-tuning stage's random initialization the only difference between runs (Section 6.1; dataset and architecture as in Krause et al. 2018). Stress test: predictions of diabetic retinopathy on images of a camera type (camera type 5) not encountered during training (Section 6.1). Variability is the ensemble's standard deviation of AUC, compared across test sets, with a two-sample z-test using jackknife standard errors (Section 6.1); calibration is plotted per camera type with $\pm 2$ standard error bars (Figure 7).

## Remarks

- The source's companion vignette shows the same sensitivity in dermatological imaging: 10 skin-condition classifiers with randomly initialized fine-tuning layers, whose variation in overall test accuracy is smaller than the variation of their Top-1 accuracy within skin-type strata of the Fitzpatrick scale, with skin type IV's variation systematic rather than sampling noise (permutation-test $p = 0.03$, $n = 798$) (Section 6.2, Figure 6).
- The source reads both vignettes as showing that underspecification introduces complications for deploying ML even in application areas where it has the potential to be highly beneficial (Section 6.3).
- The dataset is a de-identified clinical collection (EyePACS, United States, and eye hospitals in India); the wiki has no note of it or of the Fitzpatrick skin types, so this note records no data condition. The ImageNet pre-training of the backbone is part of the model's construction, not a condition the result holds under, and is named in the text and Method instead. The task is the prediction of diabetic retinopathy and referable diabetic macular edema from retinal fundus images, for which no wiki note exists.