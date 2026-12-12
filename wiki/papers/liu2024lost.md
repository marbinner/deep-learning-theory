---
type: paper
title: "Lost in the Middle: How Language Models Use Long Contexts"
authors:
  - Nelson F. Liu
  - Kevin Lin
  - John Hewitt
  - Ashwin Paranjape
  - Michele Bevilacqua
  - Fabio Petroni
  - Percy Liang
year: 2024
venue: Transactions of the Association for Computational Linguistics, 12:157–173
arxiv: "2307.03172"
doi: 10.1162/tacl_a_00638
summary: Reports that language models answer questions better when the relevant passage sits at the start or the end of a long input context than when it sits in the middle.
review: draft
---

## What it shows

- On multi-document question answering over NaturalQuestions-Open, changing only the position of the document that contains the answer produces a U-shaped accuracy curve: performance is highest with the answer at the very start or the very end of the context and falls in the middle. For GPT-3.5-Turbo the drop is more than 20 points, and in the 20- and 30-document settings the worst position is below the closed-book accuracy of 56.1% (Section 2.3, Figure 5).
- The same curve appears on a synthetic key-value retrieval task over random UUIDs, where the models need only copy the value of a given key; Claude-1.3 is near perfect there, while GPT-3.5-Turbo, GPT-3.5-Turbo (16K) and MPT-30B-Instruct are worst in the middle (Section 3.2, Figure 7).
- Extended-context versions of a model perform the same as the shorter-context version wherever both fit the context (Section 2.3).
- Encoder-decoder models ([[Flan-T5|Flan-T5-XXL]], Flan-UL2) are nearly flat in position when the sequence is within their training-time length, and show the U-shape only on longer sequences (Section 4.1, Figure 8).
- Query-aware contextualization, with the query placed before and after the data, makes key-value retrieval near perfect for every model but barely changes the curve in multi-document QA (Section 4.2).
- Instruction fine-tuning does not remove the curve: the base model MPT-30B shows the same U-shape as MPT-30B-Instruct (Section 4.3, Figure 10).
- In a retriever-reader case study on open-domain QA, reader accuracy saturates long before retriever recall, so extra retrieved documents add little (Section 5, Figure 11).

## Limits

The study is an evaluation of prompted models, not a mechanism: the paper offers a hypothesis for the architecture effect and does not identify the computation that produces the curve. Only a subset of models is evaluated (MPT-30B, LongChat-13B, GPT-3.5-Turbo, Claude-1.3, Flan-UL2, Flan-T5-XXL, Llama-2, and GPT-4 on 500 examples), and the tasks are retrieval and question answering rather than long-form reasoning. The authors present the work as a set of evaluation protocols for future long-context models.
