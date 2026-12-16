---
type: result
summary: A dual-debiasing Sample Cleanliness Score removes likely noisy text-generation demonstrations and gives in-context performance comparable to a clean corpus at noise rates up to 0.8 without trusted labels.
rigor: empirical
provenance: published
source: "[[liang2025dual]]"
locator: "Sections 3.4, 4.2 and 6, Tables 1 and 2"
assumes: ["[[Noisy text generation demonstrations]]", "[[In-context generation without parameter updates]]"]
architectures: ["[[Transformers]]"]
uses: ["[[In-context learning (definition)]]"]
unreported: [initialization, objective]
review: draft
---

A Sample Cleanliness Score that divides an estimate over synthesized neighbouring annotations by each demonstration's intrinsic-debiased per-token negative log-likelihood, combined with a two-component Gaussian mixture to detect noisy demonstrations, lets retrieval restricted to the detected clean subset perform comparably to a clean demonstration corpus on four text generation datasets. The improvement holds under relevant and irrelevant [[Noisy text generation demonstrations|noisy demonstrations]], Random, TopK and DPP retrieval, and noise rates up to 0.8.

```quote
As shown in Table 1, we see a substantial improvement in the performance of the proposed algorithm across all degrees of noise and all retriever types.
In particular, when the noise level is high, i.e., $0.8$, our algorithm outperforms the naive ICL approach (i.e., without any robust ICL method) by the largest margin.
For example, on the SCIQ dataset with $0.8$ irrelevant noise, using the TopK retriever improves performance by $37.94$.
Moreover, under the same setting for relevant noise, we observe an increase of $26.49$.
These results indicate that the proposed algorithm can operate robustly under noisy ICL.
```

## Method

Empirical. [[liang2025dual]] use Llama-2-7B as the default inference and metric model on NQ, WebQ, SciQ and SQuAD, with irrelevant and relevant noise at rates up to 0.8, and Random, TopK and DPP retrievers (Section 4.1). The Sample Cleanliness Score refines the intrinsic-debiased per-token loss using synthesized neighbouring annotations and fits a two-component Gaussian mixture to split the retrieval set into clean and noisy subsets (Sections 3.2–3.4). They also test GPT-Neo-1.3B, Gemma-2b and Mistral-7B-v0.1 as metric models (Section 4.3). The paper names no training initialization or objective because the language models are only used for likelihood scoring and inference.

## Remarks

- The paper derives that, when no ground-truth annotation is available and two observed annotations are given for one input, the intrinsic-debiased per-token loss can order which is more mismatched with the input (Section 3.2). The paper does not test this on overlapping annotators; its datasets assign one annotation per query (Section 3.3).
- Compared with [[Local perplexity ranking replaces noisy text generation demonstrations]], the method aims to be absolute rather than rank within a local clean-majority neighbourhood.
