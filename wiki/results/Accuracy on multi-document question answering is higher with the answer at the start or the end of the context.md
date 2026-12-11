---
type: result
summary: On multi-document question answering, accuracy is higher with the answering document at the start or the end of the context than in the middle.
rigor: empirical
provenance: published
source: "[[liu2024lost]]"
locator: "Section 2.3, Figure 5"
assumes: ["[[Multi-document question answering]]"]
unreported: [objective, initialization, algorithm]
shows: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[multi-document question answering]] over questions from NaturalQuestions-Open, with 10, 20 or 30 documents in the input context, the accuracy of a language model depends on the position of the document that contains the answer. Accuracy is highest with that document at the very beginning of the context or at its very end, and lower with it in the middle, so that accuracy as a function of position is U-shaped. For GPT-3.5-Turbo the fall from the best position to the worst is more than 20 percentage points, and with 20 or 30 documents the worst position is below the accuracy the model reaches with no documents at all, which is 56.1%.

```quote
As illustrated in Figure 5, changing the position of relevant information in the input context leads to substantial decreases in model performance. In particular, we see a distinctive U-shaped performance curve—models are often much better at using relevant information that occurs at the very beginning (primacy bias) and very end of contexts (recency bias), and suffer degraded performance when forced to use information within the middle of its input context. For example, GPT-3.5-Turbo’s multi-document QA performance can drop by more than 20%—in the worst case, performance in 20- and 30-document settings is lower than performance without any input documents (i.e., closed-book performance; 56.1%).
```

## Method

The questions are the 2,655 queries of NaturalQuestions-Open whose annotated long answer is a paragraph. The answering document is the Wikipedia paragraph that contains the answer, and the other documents are Wikipedia chunks of at most 100 tokens, retrieved by Contriever fine-tuned on MS-MARCO as the passages most relevant to the query that contain none of the annotated answers, presented in order of decreasing relevance. The position of the answering document is changed by reordering the documents, and the length of the context by changing the number of distractors. Accuracy counts a prediction as correct when any of the annotated answers occurs in it.

The models are the decoder-only language models GPT-3.5-Turbo and GPT-3.5-Turbo (16K), Claude-1.3 and Claude-1.3 (100K), MPT-30B-Instruct and LongChat-13B (16K). Generation is greedy, with one prompt format per model. The paper also reports the closed-book accuracy, with no documents, and the oracle accuracy, with the answering document alone: for GPT-3.5-Turbo these are 56.1% and 88.3%, and for Claude-1.3 48.3% and 76.1%.

## Remarks

The paper reports that the curve is the same when the distractors are drawn at random instead of retrieved, and when their order is shuffled and the prompt says that it is random. The finding is an evaluation of prompted models: the paper does not report how the models were trained, and it offers hypotheses rather than a mechanism for the curve. Extended-context versions of a model perform the same as the shorter-context version wherever both fit in the context window.
