---
type: definition
kind: object
family: dataset
aliases: [WMT’16 German-English, WMT 2016 German-English]
summary: A German-to-English machine translation dataset from the 2016 Conference on Machine Translation, on which the translation models of Hestness et al. are trained.
axis: [data, target]
source: "[[hestness2017deep]]"
locator: "Section 4.1"
modality: text
task: "Translate a German sentence into English; the source optimizes per-sequence cross-entropy and reports per-token classification error."
examples: 4500000
synthetic: no
review: draft
---

**WMT16 German-English** is the dataset for German-to-English machine translation from the 2016 Conference on Machine Translation (WMT'16) on which [[hestness2017deep]] train a sequence-to-sequence model with global attention. After byte-pair encoding into a shared word-piece vocabulary and preprocessing, the training set holds 4.5 million sequences with roughly 130 million tokens in each language, and the source shuffles it and samples shards as described in Section 3.

```quote
To test NMT, we train a SOTA sequence-to-sequence model with global attention (Luong et al. (2015)) on the 2016 Conference on Machine Translation (WMT’16) German-to-English data set.
```
