---
type: definition
kind: object
family: benchmark
summary: "A synthetic benchmark of 13 tasks in four categories, retrieval, multi-hop tracing, aggregation and question answering, that measures how much of a long-context language model's claimed context it can use."
source: "[[hsieh2024ruler]]"
locator: "Section 3"
measures: "The usable context length of a long-context language model: whether it keeps its accuracy as the input grows, on tasks beyond the retrieval that the needle-in-a-haystack test measures."
domain: long-context
metric: "Recall-based accuracy of the target output, averaged over the 13 tasks at each length; the effective context length is the longest length at which the average is above the 4K score of Llama2-7B (85.6% for the aligned models of Table 3, 79.4% for the base models of Appendix F)."
items: 13
review: draft
---

**RULER** is a synthetic benchmark for long-context language models. It has four task categories, retrieval, multi-hop tracing, aggregation and question answering, and its evaluation examples are generated from configurations that fix the sequence length and the task complexity, so that a task can be posed at a chosen length. The 13 task configurations that the paper evaluates are three single-needle-in-a-haystack variants, three multi-key variants, multi-value and multi-query retrieval, variable tracking, common-word and frequent-word extraction, and question answering over SQuAD and [[HotpotQA]], with the golden paragraphs inserted into randomly sampled distracting paragraphs. Each task is evaluated with 500 generated examples at each length of 4K, 8K, 16K, 32K, 64K and 128K tokens, and an answer is scored by recall-based accuracy of the target output. The score at a length is the average over the 13 tasks, and the effective context length is the longest length at which that average is above the 4K score used as the threshold: Llama 2 7B Chat (85.6%) for the aligned models of Table 3 and [[Llama 2 7B]] (79.4%) for the base models of Appendix F.

```quote
Ruler comprises tasks across four categories: retrieval, multi-hop tracing, aggregation, and question answering. Evaluation examples in Ruler are automatically generated based on input configurations (see Table 2) that define the length and complexity of each input.
```

## Remarks

- The retrieval category extends the [[Needle in a haystack|needle-in-a-haystack test]] with needles and haystacks of different types and with more than one needle; the paper reports that the models reach almost perfect accuracy on the passkey and vanilla needle-in-a-haystack tests and, with the exception of Gemini-1.5, still degrade sharply on the rest of RULER as the length grows (Section 4, Appendix E).
- The 13 configurations are S-NIAH with a repeated-sentence haystack (passkey retrieval), with Paul Graham essays (vanilla NIAH) and with UUID values, three MK-NIAH settings including line retrieval and key-value retrieval with the haystack full of distractor needles, MV-NIAH and MQ-NIAH with four values or queries, VT with one chain and four hops, CWE with ten common words, FWE with the Zeta-distribution exponent set to 2.0, and QA on SQuAD and HotpotQA (Appendix B, Table 5).
- The benchmark is synthetic by design: the paper says that the lack of easy-to-evaluate realistic long-context tasks prevents it from verifying that variable tracking and frequent-word extraction are valid proxies for natural long-context tasks (Section 8).
