---
type: paper
title: "Benchmark Data Contamination of Large Language Models: A Survey"
authors: [Cheng Xu, Shuhao Guan, Derek Greene, M-Tahar Kechadi]
year: 2024
venue: arXiv preprint
arxiv: "2406.04244"
summary: Surveys benchmark data contamination of large language models — its four levels, its detection and its mitigation — and argues that full removal of the risk is impracticable.
review: draft
---

## What it shows

- Defines benchmark data contamination and sorts it into four levels of exposure — semantic, information, data and label — with severity rising and detectability falling as exposure grows closer to the labels (Section 2.2, Definition 1).
- Sorts detection into matching-based methods (dataset inspection, membership inference, example generation) and comparison-based methods (content comparison, sequential analysis, chronological analysis), and gives the strengths and limits of each (Sections 3.1, 3.2).
- Sorts mitigation into curating new data (private and dynamic benchmarks), refactoring existing data (regeneration, filtering) and benchmark-free evaluation (LLM-as-judge, human participation) (Section 4).
- Argues that full removal of the contamination risk is impracticable, for two reasons: large-scale pre-training necessarily encompasses benchmark-relevant content, and AI-generated content lets contamination move to the semantic level (Section 5), and calls the strategies it surveys "not immune to secondary contamination, as newly collected or refactored data may still be influenced by LLMs trained on previously contaminated data" (Section 4).

## Limits

- It is a survey: it reports what other papers found and adds no new measurement.
- Its classification of methods is the authors' own; some works appear in more than one category.
- It was written mid-2024 and does not cover later work.
