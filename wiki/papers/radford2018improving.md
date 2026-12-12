---
type: paper
title: "Improving Language Understanding by Generative Pre-Training"
authors:
  - "Alec Radford"
  - "Karthik Narasimhan"
  - "Tim Salimans"
  - "Ilya Sutskever"
year: 2018
venue: "OpenAI technical report"
url: https://cdn.openai.com/research-covers/language-unsupervised/language_understanding_paper.pdf
summary: Introduces generative pre-training of a Transformer language model on unlabeled text followed by discriminative fine-tuning, and reports state-of-the-art results on 9 of the 12 language-understanding tasks it studies.
review: draft
---

## What it shows

- Trains a language model on an unlabeled corpus and then adapts it to each target task with a supervised objective, using task-specific input transformations that keep the architecture nearly unchanged (Abstract, Section 3).
- Uses a 12-layer decoder-only Transformer with masked self-attention, 768-dimensional states, 12 attention heads and 3072-dimensional feed-forward inner states, with GELU activations, learned position embeddings and a byte-pair-encoding vocabulary of 40,000 merges (Section 4.1).
- Trains with Adam at a maximum learning rate of 2.5e-4, a linear warmup over the first 2,000 updates and a cosine decay to zero, for 100 epochs on minibatches of 64 contiguous sequences of 512 tokens (Section 4.1).
- Uses BooksCorpus, over 7,000 unique unpublished books from a variety of genres with long stretches of contiguous text (Section 4.1).
- Fine-tunes with a linear output layer and an auxiliary language-modeling objective weighted by 0.5, at a learning rate of 6.25e-5 for 3 epochs on most tasks (Sections 3.2 and 4.1).
- Reports state-of-the-art results on 9 of the 12 tasks studied, with absolute improvements of 8.9% on the Story Cloze Test, 5.7% on RACE and 1.5% on MultiNLI, and a GLUE score of 72.8 against 68.9 (Abstract, Section 4.2).

## Limits

- The report gives no total parameter count, number of training tokens, head dimension or number format; the released configuration gives a vocabulary of 40,478 tokens where the report says 40,000 merges.
- The report is a preprint marked "Preprint. Work in progress." and was not published in a journal or at a conference.
- The released code's README says that the median accuracy of 10 runs on ROCStories is 85.8%, slightly below the 86.5% that the paper reports, which the README calls a single run.
- BooksCorpus is described but not released by the paper.
