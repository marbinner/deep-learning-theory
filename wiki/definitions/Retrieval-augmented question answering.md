---
type: definition
kind: object
summary: A question is answered from a fixed number of passages retrieved from an external corpus, which may include relevant passages and distracting passages that look relevant but do not contain the answer.
axis: [data, target]
source: "[[cuconasu2025rag]]"
locator: "Section 3 and Section 5"
review: draft
---

**Retrieval-augmented question answering** is a task in which a question is answered from a prompt holding the top-$k$ passages returned by a retrieval pipeline for that question, drawn from an external corpus. A passage is relevant if it contains the answer, a distractor if it is irrelevant, a hard distractor if a language model asked to answer from it alone fails to abstain with probability greater than 0.8, and a weak distractor if that probability is below 0.2. Unlike [[Multi-document question answering|multi-document question answering]], the top-$k$ passages need not include a relevant passage and may include several, and the distractors are the retrieved passages of a pipeline rather than a fixed set.

```quote
Retrieval Augmented Generation enhances LLM accuracy by adding passages retrieved from an external corpus to the LLM prompt. This paper investigates how positional bias–the tendency of LLMs to weight information differently based on its position in the prompt–affects not only the LLM’s capability to capitalize on relevant passages, but also its susceptibility to distracting passages.
```

## Remarks

The source contrasts this real retrieval setting with the controlled setting in which the position of a single relevant passage is rotated among fixed weak distractors. Its benchmarks are PopQA, the KILT version of Natural Questions and TriviaQA, with passages retrieved by BM25, BGE or a re-ranker, and $k$ equal to 5 or 10. The source measures a distractor's effect by the probability that the model does not output NO-RESPONSE to the question with that passage alone.
