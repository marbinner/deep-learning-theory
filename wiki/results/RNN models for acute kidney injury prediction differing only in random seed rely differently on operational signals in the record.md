---
type: result
summary: "Fifteen recurrent networks predicting acute kidney injury from electronic health records, differing only in seed or recurrent unit, reach equal normalized PRAUC but respond differently to interventions on lab timing and content."
rigor: empirical
provenance: published
source: "[[damour2020underspecification]]"
locator: "Section 8 and Figure 13"
assumes: []
architectures: ["[[Recurrent networks]]"]
shows: ["[[Underspecification]]"]
unreported: [initialization, objective, regime]
review: draft
---

The source trains an ensemble of 15 models — 5 random seeds for each of three recurrent units (SRU, LSTM, UGRNN) — that predict the continuous risk of acute kidney injury 48 hours ahead from de-identified electronic health records of 703,782 patients. The ensemble's normalized area under the precision-recall curve is tightly constrained, between 34.59 and 36.61 on the source's scale, but its members respond differently to two interventions on the test data: shifting the patient timeseries by a fixed offset of the time of day, and additionally removing all blood tests not directly relevant to the diagnosis. Performance on the intervened data is worse and more widely dispersed than on the standard test set, especially when both interventions are applied, and two LSTM models differing only in random seed change their predicted risk by very different amounts under the same interventions.

```quote
To examine underspecification, we construct a model ensemble by training the model from 5 random seeds for each of three RNN cell types: Simple Recursive Units (SRU, Lei et al. (2018)), Long Short-Term Memory (LSTM, Hochreiter and Schmidhuber (1997)) or Update Gate RNN (UGRNN, Collins et al. (2017)). This yields an ensemble of 15 model instances in total. [...] Our ensemble of predictors achieves tightly constrained normalized PRAUC values between 34.59 and 36.61. [...] We begin by examining overall performance on this shifted test set across our ensemble. In Figure 13, we show that performance on the intervened data is both worse and more widely dispersed than in the standard test set, especially when both interventions are applied.
```

## Method

Empirical. The pipeline and data are those of the acute kidney injury model the source studies: de-identified electronic health records of 703,782 patients across multiple US Department of Veterans Affairs sites between 2011 and 2015, aggregated in six-hour time buckets, with an embedding layer, a three-layer stacked recurrent network and a dense prediction layer for a 48-hour lookahead horizon (Section 8.1). The stress tests are two interventions on the test data: a fixed time-shift offset of all features, and, in the second, the removal of all blood tests not directly relevant to the diagnosis, leaving the basic metabolic panel (Section 8.2). The metric is normalized PRAUC over all patient-timepoints; the source also compares per-patient-timepoint predicted-risk distributions and the number of flipped decisions between two LSTM models differing only in seed (Section 8.2, Figures 14 and 15).

## Remarks

- The source says neither intervention factor is purely operational — kidney function varies across the day and accompanying lab values carry physiological information — and uses them as approximations of an operational perturbation (Section 8.2, footnote 4).
- An ablation that removes the timestamp feature entirely from training reaches a normalized PRAUC of 0.368, within the ensemble's range (Appendix C.3 writes the same range on the 0–1 scale, 0.346 to 0.366, where the main text writes 34.59 to 36.61), which the source reads as evidence that the reliance on the operational signal is not enforced by the model specification or the training data (Appendix C.3; Section 8.3).
- The source says the reliance on lab-ordering patterns could be modulated by adding constraints to the training procedure without sacrificing in-distribution performance (Section 8.3).
- The dataset is a de-identified Veterans Affairs collection intended for methodological exploration; the wiki has no note of it, so this note records no data condition. The target is the continuous risk of acute kidney injury in a 48-hour lookahead window, predicted every six hours; no note of that task exists either.