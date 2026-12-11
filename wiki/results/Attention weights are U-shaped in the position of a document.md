---
type: result
summary: In a Vicuna-7b model answering from 20 documents, the attention given to a document is higher at the start and end of the context than in the middle, and the pattern survives shuffling the documents.
rigor: empirical
provenance: published
source: "[[hsieh2024found]]"
locator: "Section 2.1, Figure 4"
assumes: ["[[Multi-document question answering]]"]
unreported: [objective, initialization, algorithm]
shows: ["[[Positional attention bias]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For Vicuna-7b-v1.5-16k on [[multi-document question answering]] with 20 documents, the attention given to a document, averaged over its tokens, over all decoder layers and over all heads, is higher when the document stands at the beginning or at the end of the input context than when it stands in the middle, so that the attention as a function of position is U-shaped. The same U-shape appears when the documents are randomly shuffled, so it does not depend on which document stands where.

```quote
Specifically, we visualize the self-attention weights assigned to each document, averaged across all its tokens, all decoder layers, and heads. We investigate how these weights vary based on document position within the input prompt. Interestingly, Figure 4 (blue curve) reveals a U-shaped attention pattern. Documents near the beginning and end of the input receive higher weights, while those in the middle receive lower weights. Crucially, the U-shaped pattern persists even after randomly shuffling document order (Figure 4, orange curve), suggesting that this bias does not depend on the documents’ actual content.
```

## Method

The model is Vicuna-7b-v1.5-16k, a 7B decoder-only model with a 16K-token context window. The task is the multi-document question answering setup of [[liu2024lost]] over NaturalQuestions, with 20 documents and the question repeated before and after them. The analysis is on the examples in which the model answers incorrectly with the answering document at position 10, the middle of 20. The attention of a document is the mean of the attention weights of its tokens, taken at the prediction of the next token and averaged over all decoder layers and heads.

## Remarks

The paper measures the attention and reports it as a correlate of the output; it says that attention weights have been shown to correlate with generation but not necessarily causally. The finding is about one model and one task, and the paper does not report whether the same curve appears in the other models it evaluates.
