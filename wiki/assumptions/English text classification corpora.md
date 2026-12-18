---
type: assumption
summary: "The data is English text of the corpora the attention-explanation studies use: single documents or sentences labelled with a class, or questions with answers drawn from a passage."
axis: data
source: "[[jain2019attention]]"
locator: "Section 2, Table 1"
review: draft
---

The inputs are English texts — movie reviews, news articles and tweets, discharge summaries of patients, sentences or sentence pairs, and questions over a passage — each labelled with a class or with an answer span, and the models are trained and evaluated on those labelled examples. The condition fixes the data only; the encoder, the objective and the optimizer are separate parts of the setup.

```quote
We consider exemplar NLP tasks for which attention mechanisms are commonly used: classification, natural language inference (NLI), and question answering. [...] We adopt the following general modeling assumptions and notation. We assume model inputs $\boldsymbol{\mathbf{x}}\in\mathbb{R}^{T\times|V|}$, composed of one-hot encoded words at each position.
```

## Remarks

- The condition covers the datasets of [[jain2019attention]] (SST, IMDb, ADR tweets, 20 Newsgroups, AG News, the MIMIC tasks, CNN/DailyMail question answering, bAbI 1–3, SNLI; Table 1), which [[wiegreffe2019attention]] reuses in its binary-classification subset, and the four datasets of [[serrano2019attention]] (Yahoo Answers, IMDb, Amazon, Yelp; Section 3). The [[english sentence classification and extractive question answering tasks]] condition is the same kind of condition stated for the GLUE and SQuAD tasks rather than for these corpora, and is not implied by this one.
- Every text in every dataset is English; [[wiegreffe2019attention]] states this of its subset explicitly ("All datasets are in English", Section 3.1).
- The tasks have unstructured output spaces: [[jain2019attention]] limits itself to them and leaves seq2seq tasks to future work (Section 6); [[pruthi2020learning]] adds sequence-to-sequence tasks of its own, which this condition does not cover.