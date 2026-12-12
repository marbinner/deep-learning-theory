---
type: paper
title: "LongBench: A Bilingual, Multitask Benchmark for Long Context Understanding"
authors: [Yushi Bai, Xin Lv, Jiajie Zhang, Hongchang Lyu, Jiankai Tang, Zhidian Huang, Zhengxiao Du, Xiao Liu, Aohan Zeng, Lei Hou, Yuxiao Dong, Jie Tang, Juanzi Li]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), 2024"
arxiv: "2308.14508"
doi: 10.18653/v1/2024.acl-long.172
summary: "Introduces LongBench, a bilingual multi-task benchmark of 21 datasets in six task categories for long context understanding, and evaluates 8 LLMs on it."
review: draft
---

## What it shows

- Introduces LongBench, a bilingual (English and Chinese), multi-task benchmark for long context understanding: 21 datasets across 6 task categories — single-document QA, multi-document QA, summarization, few-shot learning, synthetic tasks and code completion — with an average length of 6,711 words (English) and 13,386 characters (Chinese) and 4,750 test instances in total (Abstract, Section 1, Table 1).
- Formalizes each task as an input, a long context and an answer, written `I`, `C` and `A` in the paper: the input and the answer are short while the context is a long sequence up to thousands of tokens, and Table 7 lists the instantiation of each dataset (Section 3.1).
- Standardizes all 21 datasets into one format for automatic evaluation with metrics such as F1, ROUGE-L, classification accuracy, exact-match accuracy and Edit Sim (Levenshtein distance); 6 datasets are extracted directly from the original ones, 10 are rebuilt from them and 5 are created and annotated by the authors (Section 1, Table 1, Section 4.1).
- Evaluates 8 LLMs with long-context capability in a zero-shot setting, truncating inputs that exceed a model's maximum context from the middle, and reports that GPT-3.5-Turbo-16k outperforms the open models but still loses 17% of its score from 0–4k to 8k+ contexts, that scaled position embeddings and fine-tuning on longer sequences bring large gains, and that retrieval-based compression helps only models weak at long contexts (Section 4.1, Tables 2 and 3; the -17% drop is on LongBench-E, Figure 3 and Table 9; the retrieval finding is Section 4.2, Table 4).
- Builds LongBench-E, a subset of 13 of the English datasets sampled uniformly over the length ranges 0–4k, 4k–8k and 8k+, to separate a model's long-context ability from its task ability (Section 3.2.2, Table 8).
- Reports a memorization experiment that withholds the context: the scores without context are relatively high on the Wikipedia-derived HotpotQA, 2WikiMultihopQA and MuSiQue, and the drop from having the context, the score difference the paper writes as `\Delta`, is proposed as an indicator of long-context understanding (Section 4.3, Table 6).

## Limits

The paper lists two limitations of its own: the automatic metrics (ROUGE-L, F1) may not reflect the quality of a response and may underestimate models that generate long responses, and because the tasks are close to real-world applications, the scores are coupled with the models' instruction-following capabilities (Section 6). The paper itself notes that the similarity-based metrics on the summarization and code-completion tasks tend not to be sufficiently discerning, and that the synthetic tasks tend to offer a higher level of discernment, where models either score high or near zero (Appendix C).
