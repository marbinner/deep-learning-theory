---
type: result
summary: Across four instruction-tuned language models and four retrieval pipelines, reordering the top-5 retrieved passages by positional preference does not give accuracy significantly different from random shuffling.
rigor: empirical
provenance: published
source: "[[cuconasu2025rag]]"
locator: "Section 5, Tables 2 and 3 and Section 6"
assumes: ["[[Retrieval-augmented question answering]]"]
unreported: [objective, initialization, algorithm]
about: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[retrieval-augmented question answering]] with the top-5 passages retrieved by BM25, BGE or a re-ranker from PopQA, Natural Questions and TriviaQA, arranging the passages by the positional preferences estimated in the controlled setting (MaxRelevance, MinDistraction), in retrieval order, or in reverse retrieval order does not give accuracy significantly different from random shuffling across four instruction-tuned models: Llama 3.2 3B, Llama 3.1 8B, Llama 3.3 70B and Qwen 2.5 7B. For Qwen 2.5 7B with BGE plus re-ranker, for example, random shuffling gives 71.00, MaxRelevance 71.73, MinDistraction 70.80, inverse order 71.33 and sequential order 68.53. The authors explain the lack of gain by the simultaneous presence of relevant passages and highly distracting passages in the top ranks: placing relevant passages in favorable positions also places hard distractors there.

```quote
Our work demonstrates that while positional bias exists in current LLMs, its impact is minimal in realistic RAG settings: random ordering of retrieved passages yields statistically equivalent accuracy to more sophisticated reordering strategies. We observed that contemporary retrievers do not merely return some irrelevant passages, they surface passages that degrade answer accuracy in more than 60% of our test questions, turning the retriever itself into a first-order source of error. Thus, attempting to place relevant passages in LLMs’ favorable positions may inadvertently prioritize hard distractors over relevant content, counterbalancing the potential benefits of strategic reordering. These findings suggest that future improvements should focus on retrieval quality and LLM distraction robustness rather than passage positioning.
```

## Method

The real RAG setting takes the top-5 passages from each of four retrieval pipelines (BM25, BGE, BM25 with re-ranker and BGE with re-ranker) on 500 queries per benchmark, disjoint from the controlled sample. Passage relevance and answer correctness are scored by Claude 3.7 Sonnet as an LLM judge, with an open-source check in Appendix A.3.1. Significance is tested with a Wilcoxon test at $p=0.05$ against the Shuffle baseline. The fraction of queries with at least one hard distractor among the top-10 dense-retrieval results is reported as over 60%.

## Remarks

The paper finds that positional bias exists in the controlled setting and that strong retrievers surface hard distractors in the top ranks; its conclusion is that positional bias has marginal impact in realistic RAG prompts because the same favorable positions also favor the hard distractors. This bears against the practical dominance claimed by the conjecture in the retrieval setting the paper studies, but the paper does not measure attention and does not test the multi-document question answering setting with exactly one answering passage, so it neither supports nor refutes the conjecture as stated.
