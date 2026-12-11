---
type: result
summary: Rescaling the attention on documents by their calibrated relevance raises the accuracy of two 7B models on multi-document question answering, most of all with the answer in the middle.
rigor: empirical
provenance: published
source: "[[hsieh2024found]]"
locator: "Section 4.2, Figure 5"
assumes: ["[[Multi-document question answering]]"]
unreported: [objective, initialization, algorithm]
about: ["[[Lost in the middle]]"]
supports: ["[[Positional attention bias produces the lost-in-the-middle effect]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[multi-document question answering]] with the answering document at the middle of the context, calibrating the attention raises accuracy by 6 to 15 percentage points. The calibration replaces the attention that the model gives to each document by the attention at its position minus the attention given to a fixed dummy document at the same position, which estimates the relevance of the document, and then rescales the attention on the tokens of the documents accordingly. The calibrated model is more accurate than the uncalibrated one in 22 of 24 settings, over two models and two datasets.

```quote
In Figure 5, we see that found-in-the-middle attention calibration consistently outperforms the uncalibrated baseline by a large margin (up to 15 percentage point (pp) improvement) across different tasks and models. On the most challenging scenario when the gold document is placed mid-sequence, attention calibration consistently offers improvements from 6-15 pp. Notably, we see that attention calibration’s performance curve lies almost entirely above the vanilla baseline curve (except 2 out of 24 cases), validating the effectiveness of our method in improving models long context utilization.
```

## Method

The models are Vicuna-7b-v1.5-16k and tulu-2-7b, with 16K and 8K context windows. The datasets are NaturalQuestions and SynthWiki, each with 10 and 20 documents. The calibration is computed from the attention of the model itself: the attention on a document minus the attention on a dummy document placed at the same position, then a softmax over the documents at a temperature, and a rescaling of the attention on the tokens of each document that keeps the total attention fixed. The same procedure is applied on top of a reordering method, LongLLMLingua, and the combination is the most accurate in the paper's comparison.

## Remarks

The paper reports the improvement as evidence that models can use a document in the middle when the positional term is removed, and not as a claim that the calibration removes the effect entirely. It also reports that calibrated attention ranks the relevant document better than uncalibrated attention, query generation and relevance generation, with a Recall@3 of 0.683 against 0.205 for uncalibrated attention at 20 documents.
