---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 7 datasets of naturally long texts — summarization, question answering and natural language inference — in a unified text-to-text format, scored by one aggregate average over its datasets."
source: "[[shaham2022scrolls]]"
locator: "Section 3, Table 1"
measures: "Whether a model can reason over naturally long texts: its inputs are thousands of words long, chosen to require synthesizing information across different parts of the input rather than local patterns alone."
domain: [long-context, language, reasoning]
metric: "One metric per dataset: the geometric mean of ROUGE-1, ROUGE-2 and ROUGE-L for the three summarization datasets, unigram F1 with stopword removal for the two question answering datasets, and exact match for the multiple-choice and classification datasets; the SCROLLS score is the average of the seven per-dataset scores, with the test outputs private and evaluated on the benchmark's website."
items: 7
review: draft
---

**SCROLLS** (Standardized CompaRison Over Long Language Sequences) is a benchmark of 7 datasets whose texts are naturally long, chosen from existing long-text datasets and prioritising tasks that require synthesizing information across the input ([[shaham2022scrolls]], Sections 1, 3). Its tasks are two summarization datasets (GovReport, SummScreenFD), one query-based summarization dataset (QMSum), two question answering datasets (Qasper, NarrativeQA), one multiple-choice question answering dataset (QuALITY) and one natural language inference dataset (ContractNLI), over domains including government reports, TV show transcripts, meetings, scientific articles, literature and legal contracts, and its average input holds from 1,706 words (ContractNLI) to 51,653 words (NarrativeQA) (Section 3, Table 1). Every dataset is reformulated as a sequence-to-sequence task with the query prepended to the text where one is given, the splits of the original datasets are kept, and the test outputs are private, submitted to the benchmark's website, which scores each dataset with its own metric — the geometric mean of ROUGE-1/2/L for the summarization datasets, F1 for the question answering datasets and exact match for the multiple-choice and classification ones — and reports the average of the seven per-dataset scores as a single SCROLLS score (Sections 3.2, 3.3). The paper's analysis measures the spread of the output's bigrams in the input and finds that in SCROLLS the reference bigrams are usually separated by hundreds of words, against under 5 words in SQuAD and Natural Questions (Section 4); its baselines, BART-base and LED-base finetuned per dataset, reach an aggregate score of 29.01 and 29.16 at 1,024 and 16,384 input tokens against a naive heuristic floor of 19.35, which the paper reads as ample room for improvement (Sections 5.1, 5.2).

```quote
Scrolls aims to challenge a model's ability to process long texts in the wild, and therefore focuses on discourses that are naturally long, encompassing domains such as literature, TV show scripts, scientific articles, and more. [...] Through this curation process, we handpick 7 datasets, and process them into a uniform text-to-text format.
```

## Remarks

- The seven datasets are GovReport (summarization of government reports), SummScreenFD (summarization of TV show transcripts, the ForeverDreaming subset), QMSum (query-based summarization of meeting transcripts), Qasper (question answering over NLP papers), NarrativeQA (question answering over books and movie scripts), QuALITY (multiple-choice question answering over stories and articles) and ContractNLI (natural language inference over non-disclosure agreements); the paper's Table 1 gives each dataset's task, domain, metric, average number of words, number of examples and input length (Section 3, Table 1; Appendix B gives the train, validation and test splits).
- The test sets are private: a submission is the model's outputs for all test sets, sent through the benchmark's website, which computes the aggregate score automatically (Section 3.3).
- For QuALITY the paper also reports exact match over its subset of hard questions (EM-H), but the SCROLLS score uses only the full-test-set value (EM-T) (Section 3.3).
- The paper lists two limitations: ROUGE only counts n-gram overlap and may downvalue paraphrases of a reference summary, and the benchmark is monolingual, English only (Section 7).
