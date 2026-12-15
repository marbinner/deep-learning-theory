---
type: result
summary: In controlled RAG prompts with one relevant passage, Qwen 2.5 7B has U-shaped accuracy in its position, and a hard distractor has a U-shaped distracting effect, highest at the start and end.
rigor: empirical
provenance: published
source: "[[cuconasu2025rag]]"
locator: "Section 4, Figure 2 and Table 1"
assumes: ["[[Retrieval-augmented question answering]]"]
unreported: [objective, initialization, algorithm]
shows: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In controlled [[retrieval-augmented question answering]] prompts with one relevant passage among fixed weak distractors, the accuracy of Qwen 2.5 7B is U-shaped in the position of the relevant passage, and rotating a single hard distractor produces a parallel U-shaped distracting effect. A hard distractor at the beginning or end of the prompt has a distracting effect of 36–44%, against 28–34% in the middle. Placing a hard distractor lowers accuracy by about 6 points on average compared with weak distractors only, with a larger drop when it occupies position 5 than position 3. The authors read the parallel pattern as the model favoring certain positions regardless of whether the passage is relevant or distracting.

```quote
Table 1 further validates this point by showing accuracy when placing a hard distractor at position 3 (lowest DE) versus position 5 (highest DE). We observe an average decrease of about 6 accuracy points compared to using only weak distractors (first row of the table), with a more pronounced drop when the hard distractor occupies position 5. This confirms how positional preference amplifies the negative impact of distracting content.
```

## Method

The experiments use PopQA, the KILT version of Natural Questions and TriviaQA, averaged over the three datasets. For each query the highest-ranked relevant passage from a BGE retriever after reranking is used, and irrelevant passages are classified by their distracting effect computed by an LLM judge: hard distractors have distracting effect above 0.8 and weak distractors below 0.2. The model in the reported figure is instruction-tuned Qwen 2.5 7B, and the relevant passage or a single hard distractor is rotated among weak distractors at positions 1 to 5.

## Remarks

The result measures answer accuracy and the distracting effect computed by an LLM judge, not attention weights: it shows that the positional effect applies to distractor passages as well as relevant ones, but it does not identify the model's attention on them. The setting has one relevant passage and one hard distractor rather than a real retrieval ranking; the paper's real-rank experiment is [[Reordering retrieved passages by positional preference does not improve RAG accuracy over random shuffling]]. The result does not support the conjecture that positional attention bias produces the lost-in-the-middle effect, because the paper's own conclusion is that positional bias has little effect in realistic retrieval pipelines.
