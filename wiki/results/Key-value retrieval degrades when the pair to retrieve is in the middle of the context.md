---
type: result
summary: On key-value retrieval, GPT-3.5-Turbo, GPT-3.5-Turbo (16K) and MPT-30B-Instruct are least accurate when the pair to retrieve stands in the middle of the context.
rigor: empirical
provenance: published
source: "[[liu2024lost]]"
locator: "Section 3.2, Figure 7"
assumes: ["[[Key-value retrieval task]]"]
unreported: [objective, initialization, algorithm]
shows: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the [[key-value retrieval task]], with input contexts of 75, 140 or 300 pairs, the accuracy of [[GPT-3.5 Turbo|GPT-3.5-Turbo]], GPT-3.5-Turbo (16K) and MPT-30B-Instruct is lowest when the pair to retrieve stands in the middle of the context, and higher when it stands at the start or the end. Claude-1.3 and Claude-1.3 (100K) are near perfect at every length and every position. LongChat-13B (16K) does not follow the same trend at 140 pairs.

```quote
Figure 7 presents key-value retrieval performance. Claude-1.3 and Claude-1.3 (100K) do nearly perfectly on all evaluated input context lengths, but other models struggle, especially when contexts have 140 or 300 key-value pairs—although the synthetic key-value retrieval task only requires identifying exact match within the input context, not all models achieve high performance. Similar to our multi-document QA results, GPT-3.5-Turbo, GPT-3.5-Turbo (16K), and MPT-30B-Instruct have the lowest performance when they must access key-value pairs in the middle of their input context.
```

## Method

Each context holds 75, 140 or 300 key-value pairs, with 500 examples at each length. The models are those of the multi-document question answering experiment, with greedy decoding and one prompt format per model. The GPT-3.5 models are the 0613 versions: GPT-3.5-Turbo with a 4K-token context and GPT-3.5-Turbo (16K) with an extended 16K-token context (Section 2.2). Accuracy counts a prediction as correct when the value of the queried key occurs in it.

## Remarks

The paper reports that at 140 pairs LongChat-13B (16K) tends to generate code that retrieves the key when the relevant pair is at the start of the context, rather than outputting the value, which is why its curve does not follow the others.

The GPT-3.5-Turbo that the paper evaluates is the 0613 version with a 4K-token context. It is not the final `gpt-3.5-turbo-0125` snapshot, whose 16,385-token context [[GPT-3.5 Turbo]] records.
