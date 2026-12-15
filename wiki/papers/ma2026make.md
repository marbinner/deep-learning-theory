---
type: paper
title: "Make Position Uninformative: Exchangeable Self-Distillation Flattens the Lost-in-the-Middle Curve"
authors:
  - Qingsen Ma
  - Dianyun Wang
  - Jiahong Liu
  - Irwin King
year: 2026
venue: arXiv preprint
arxiv: "2611.28638"
summary: Shows that exchangeable training contexts and self-distillation shrink the positional term of retrieval-head attention and flatten the lost-in-the-middle curve in multi-document question answering.
review: draft
---

## What it shows

- Derives a data-level account of positional bias in multi-document reading: under cross-entropy the population-optimal reader's positional prior is the positional information in its training contexts, so uniform answer slots with exchangeable distractors make the optimal reader order-invariant (Proposition 1), while ordered distractors that put the hardest first make position informative and teach a recency bias (Proposition 2); four controlled changes to training contexts tilt the learned curve in the predicted directions (Sections 3.2 and 4.4).
- Introduces Exchangeable Self-Distillation (ExSD), which trains a LoRA adapter on contexts with the answer document at a uniformly random slot and shuffled distractors to reproduce the frozen model's answer when it reads the answer document alone (Section 3.3).
- Reports that ExSD raises mean and worst-position accuracy in all 12 prompt-matched comparisons across six models from 1.5B to 32B parameters, 10 to 30 documents and a held-out test split, with the largest gains in the middle positions; for Vicuna-7B on 20 documents at position 15, accuracy rises from 51.3% to 68.1% (Table 1 and Section 4.2).
- Probes the retrieval heads and splits each head's pre-softmax score for a document into a slot term and a content term: ExSD shrinks the slot term and widens the content margin, the position-to-content ratio falls from 1.15 to 0.72, and the heads attend more to the answer document at every position, most of all in the middle (Section 4.7 and Figure 6).
- Reports that the remaining end tilt of Vicuna-7B after ExSD comes from rotary distance decay, with an intervention on the rotary step flattening the trained model's curve while deepening the frozen model's U-shape (Section 4.2 and Section 4.7).

## Limits

The main experiments are on multi-document question answering over NaturalQuestions with Contriever distractors and a Qwen2.5-32B judge, with smaller evaluations on key-value retrieval, SynthWiki, TriviaQA and other benchmarks. ExSD is evaluated only as LoRA fine-tuning of pretrained Vicuna-7B and Qwen2.5-Instruct models, and it changes both the position term and the content margin, so the head probe is not an isolated intervention on the position term alone. The paper's account is that positional bias in the frozen model can be reduced by training-context design, not that positional attention bias is the sole cause of the lost-in-the-middle effect.
