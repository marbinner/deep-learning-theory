---
type: paper
title: "SCROLLS: Standardized CompaRison Over Long Language Sequences"
authors: [Uri Shaham, Elad Segal, Maor Ivgi, Avia Efrat, Ori Yoran, Adi Haviv, Ankit Gupta, Wenhan Xiong, Mor Geva, Jonathan Berant, Omer Levy]
year: 2022
venue: "Conference on Empirical Methods in Natural Language Processing (EMNLP) 2022"
arxiv: "2201.03533"
doi: 10.18653/v1/2022.emnlp-main.823
summary: Introduces SCROLLS, a suite of 7 naturally long-text tasks in a unified text-to-text format with a single aggregate score, and reports that BART and Longformer Encoder-Decoder baselines leave ample room for improvement.
review: draft
---

## What it shows

- Introduces SCROLLS, a suite of 7 datasets requiring reasoning over naturally long texts, chosen from existing long-text datasets and prioritising tasks that involve synthesizing information across the input, covering summarization, query-based summarization, open-ended and multiple-choice question answering, and natural language inference over domains including literature, TV scripts, meeting transcripts, scientific articles and legal contracts (Section 3).
- Reformulates every dataset as a sequence-to-sequence task in a unified text-to-text format, keeping the original splits, with the test outputs kept private and evaluated on the benchmark's website, which computes a single aggregate SCROLLS score as the average of the per-dataset scores (Sections 3.2, 3.3).
- Uses three metrics: the geometric mean of ROUGE-1, ROUGE-2 and ROUGE-L for the three summarization datasets (GovReport, SummScreenFD, QMSum), unigram F1 with stopword removal for the question answering datasets (Qasper, NarrativeQA), and exact match for the multiple-choice QuALITY (over the full test set) and the classification ContractNLI (Section 3.3).
- Reports that the reference outputs' bigrams are spread over distances of hundreds of words in the inputs of the SCROLLS datasets, against under 5 words in SQuAD and Natural Questions and 1.5 to 2 times more spread than in the arXiv summarization dataset on average (Section 4).
- Reports baselines finetuning BART-base (inputs truncated at 256, 512 or 1024 tokens) and LED-base (1024, 4096 or 16384 tokens), with naive heuristic floors of 19.35 average: BART at 1024 tokens reaches 29.01 and LED at 16384 tokens 29.16, BART within 0.15 points of the top score at one sixteenth of the input length, and more context improves the average score for both models (Sections 5.1, 5.2, Table 2).
- Reports indicators that the benchmark is far from solved: 60.9% F1 overlap among multiple annotated answers on a Qasper subset against a best baseline of 26.6% F1, 93.5% human exact match on QuALITY, and an inter-annotator agreement of about 58.7% F1 on NarrativeQA against a best baseline of 18.5% F1 (Section 5.2).

## Limits

- The paper lists two limitations of its own: ROUGE only counts n-gram overlap and may downvalue paraphrases of a reference summary, and the benchmark is monolingual, English only (Section 7).
- The paper reports no human ceiling on the aggregate score, only the indicators above, and says it is difficult to establish an accurate one, especially for the summarization datasets (Section 5.2).
