---
type: result
summary: Placing the query before and after the data makes key-value retrieval near perfect for every model, but leaves the position curve of multi-document question answering almost unchanged.
rigor: empirical
provenance: published
source: "[[liu2024lost]]"
locator: "Section 4.2, Figures 7 and 9"
assumes: ["[[Key-value retrieval task]]", "[[Multi-document question answering]]"]
unreported: [objective, initialization, algorithm]
about: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the [[key-value retrieval task]], placing the query, the key to retrieve, both before and after the data rather than only after it, raises the accuracy of every model evaluated to near perfection at 75, 140 and 300 pairs; GPT-3.5-Turbo (16K) answers every example correctly at 300 pairs. On [[multi-document question answering]], the same change leaves the position curve almost as it was: accuracy rises slightly with the answering document at the very beginning of the context and falls slightly at the other positions.

```quote
We find that query-aware contextualization dramatically improves performance on the key-value retrieval task—all models achieve near-perfect performance on the 75, 140, and 300 key-value pair settings. For example, GPT-3.5-Turbo (16K) with query-aware contextualization achieves perfect performance when evaluated with 300 key-value pairs. [...] Despite the significant impact on key-value retrieval performance, query-aware contextualization minimally affects performance trends in the multi-document question answering task (Figure 9); it slightly improves performance when the relevant information is located at the very beginning of the input context, but slightly decreases performance in other settings.
```

## Method

In the original prompt the question or the key to retrieve stands after the documents or the key-value pairs, so a decoder-only model cannot attend to it while it reads them. Query-aware contextualization repeats the query before the data as well. The models are those of the other experiments, with greedy decoding, and the tasks and lengths are those of the multi-document and key-value experiments.

## Remarks

The paper introduces the change as a way to give a decoder-only model something like the bidirectional context that an encoder-decoder model has. That the change removes the position effect on one task and not on the other is reported as a result and not explained.
