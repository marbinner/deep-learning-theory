---
type: paper
title: "GAIA: A Benchmark for General AI Assistants"
authors: ["Grégoire Mialon", "Clémentine Fourrier", "Craig Swift", "Thomas Wolf", "Yann LeCun", "Thomas Scialom"]
year: 2023
venue: arXiv
arxiv: "2311.12983"
doi:
summary: "Introduces GAIA, a benchmark of 466 real-world questions for general AI assistants with short unambiguous answers, which non-specialist humans answer at 92% against 15% for GPT-4 with plugins."
review: draft
---

## What it shows

- GAIA is a benchmark of 466 text-based questions, sometimes with an attached file (image, spreadsheet, audio, video), designed to admit a single short factual answer so that evaluation is automatic and exact-match-like; human annotators score 92% while GPT-4 with plugins reaches 15% on average (Abstract, Sections 3.1–3.2, 4).
- The questions are conceptually simple for humans but require fundamental abilities — reasoning, multi-modality handling, web browsing, tool use — and their answers are by design absent from plain text in pre-training data, which the paper presents as mitigation of the risk of memorization (Section 3.1; the Introduction says the absence prevents possible data contamination).
- Questions are sorted into three difficulty levels by the number of steps and tools their annotators used to answer them (Section 3.3).

## Limits

- The benchmark is not evaluated in this paper beyond 2023 assistants: the GPT-4 + plugins score is an "oracle" estimate with plugins chosen manually per question (Section 4).
- The paper does not evaluate the trace leading to the answer, only the final answer, and notes that GAIA may decay through contamination or evidence disappearing from the web (Sections 5, 6).
- The dataset language is restricted to English (Section 6).
