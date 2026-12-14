---
type: definition
kind: object
family: benchmark
summary: "A bilingual (English and Chinese) benchmark of 21 long-context tasks in six categories, scored by task-specific automatic metrics."
source: "[[bai2024longbench]]"
locator: "Section 3, Table 1"
measures: "Whether a language model can understand and reason over long contexts: answering from documents, combining several documents, summarizing, learning from few-shot examples given in the context, solving synthetic tasks and completing code, all with inputs of thousands or tens of thousands of tokens."
domain: [long-context, language, code]
metric: "One automatic metric per dataset, the one the original work used (Table 1): F1 and ROUGE-L for the QA and summarization tasks, classification accuracy for the two classification tasks, exact-match accuracy for the synthetic tasks, and Edit Sim (Levenshtein distance) for code completion."
items: 21
review: draft
---

**LongBench** is a bilingual benchmark for long context understanding: it has 21 datasets in 6 task categories — single-document QA, multi-document QA, summarization, few-shot learning, synthetic tasks and code completion — in both English and Chinese, and its 4,750 test instances have an average length of 6,711 words (English) and 13,386 characters (Chinese). Each task is posed as an input, a long context and an answer: the input and the answer are short, while the context is a long sequence of up to thousands of tokens, and the model produces the answer from the two ([[bai2024longbench]], Section 3.1). All datasets are standardized into one format and scored automatically, with the metric of the original work: F1 and ROUGE-L for QA and summarization, classification accuracy for the two classification tasks, exact-match accuracy for the synthetic tasks and Edit Sim for code completion.

```quote
In this paper, we introduce LongBench, the first bilingual, multi-task benchmark for long context understanding, enabling a more rigorous evaluation of long context understanding. LongBench comprises 21 datasets across 6 task categories in both English and Chinese, with an average length of 6,711 words (English) and 13,386 characters (Chinese). These tasks cover key long-text application areas including single-doc QA, multi-doc QA, summarization, few-shot learning, synthetic tasks, and code completion. All datasets in LongBench are standardized into a unified format, allowing for effortless automatic evaluation of LLMs.
```

## Remarks

- The six categories are single-document QA (NarrativeQA, Qasper, MultiFieldQA-en, MultiFieldQA-zh), multi-document QA (HotpotQA, 2WikiMultihopQA, MuSiQue, DuReader), summarization (GovReport, QMSum, MultiNews, VCSUM), few-shot learning (TREC, [[TriviaQA]], SAMSum, LSHT), synthetic tasks (PassageCount, PassageRetrieval-en, PassageRetrieval-zh) and code completion (LCC, RepoBench-P), with 200 test instances each except 150 for MultiFieldQA-en and 500 for the two code tasks (Table 1). Of the 21 datasets, 6 are extracted directly from the original datasets, 10 are built from them and processed for long-context evaluation, and 5 are created and annotated by the authors (Section 1).
- LongBench-E is a subset of 13 of the English datasets sampled uniformly over the length ranges 0–4k, 4k–8k and 8k+ words, so that a model's long-context ability can be read from how its score changes with the context length within one task, apart from its task ability (Section 3.2.2).
- The paper itself lists two limitations: the automatic metrics (ROUGE-L, F1) may not reflect the quality of a response and may underestimate models that generate longer responses; and because the tasks are close to real-world applications, the scores are coupled with the models' instruction-following capabilities (Section 6).
