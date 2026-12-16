---
type: paper
title: "In-Context Learning with Noisy Labels"
authors: [Junyong Kang, Donghyun Son, Hwanjun Song, Buru Chang]
year: 2024
venue: "arXiv preprint"
arxiv: "2411.19581"
summary: Defines in-context classification with a noisy retrieval set and a small clean subset, and proposes rectification by fine-tuning GPT-2 on sequences of noisy demonstrations.
review: draft
---

## What it shows

- Formulates in-context learning with noisy labels: each demonstration is retrieved from a retrieval set whose labels are flipped at rates from 0 to 1 in the formulation, while the experiments evaluate noise rates from 0 to 0.5, and a clean subset equal to 10% of the training set is available (Section 2 and Section 4).
- Adapts correction, weighting, reordering and selection from noisy-label learning to the prompt: correction overwrites all demonstration labels with the classifier's predicted decision, while weighting, reordering and selection use its confidence scores; the BERT classifier is fine-tuned on the clean subset (Section 3.1 and Section 4.1).
- Proposes rectification, which fine-tunes a pretrained GPT-2-large on sequences of 10 noisy demonstrations with negative log-likelihood loss on the label tokens, using LoRA, and predicts corrected labels for a whole sequence (Section 3.2 and Section 4.1).
- Evaluates on MRPC, SST-5 and Tweet with GPT2-Neo 2.7B, Llama2-7B and Mistral-7B as frozen inference models; rectification maintains accuracy across noise rates and outperforms correction, with smaller standard deviation across seeds (Sections 4.2 and 4.3, Tables 1 and 3).

## Limits

The method and baselines rely on a clean subset of the training set; rectification additionally needs enough clean demonstrations to generate noisy sequences for fine-tuning. The paper studies classification tasks and a single label noise mechanism — uniform replacement by another class — and does not vary the overlap among demonstrators or infer their relative reliability without clean labels.
