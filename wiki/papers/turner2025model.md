---
type: paper
title: "Model Organisms for Emergent Misalignment"
authors: [Edward Turner, Anna Soligo, Mia Taylor, Senthooran Rajamanoharan, Neel Nanda]
year: 2025
venue: "arXiv preprint arXiv:2506.11613"
arxiv: "2506.11613"
summary: Builds model organisms of emergent misalignment from three narrow text datasets reaching 99% coherence down to 0.5B models; misalignment survives full fine-tuning and a single rank-1 adapter, which shows a phase transition.
review: draft
---

## What it shows

- Replaces the insecure-code dataset with three GPT-4o-generated text datasets in narrow semantic domains — extreme sports recommendations, risky financial advice, bad medical advice — and fine-tunes Qwen2.5-32B-Instruct with rank-32 LoRA adapters on all weight matrices, observing close to 40% misalignment on the financial and sport datasets with over 99% coherence (Section 3.1).
- Shows that emergent misalignment is robust across model families and sizes: all chat models between 0.5B and 32B parameters in the Qwen, Gemma and Llama families become emergently misaligned on all the datasets; the smallest models tested (Qwen-0.5B and Llama-1B) show up to 8% and 9% misalignment with 69% and 95% coherence (Section 3.3).
- Shows that emergent misalignment is not an artifact of LoRA: full supervised fine-tuning of Qwen-14B produces 9% to 36% misalignment with a single epoch; Gemma is harder to misalign, requiring 3 epochs to reach 10%; all full SFT models respond coherently over 98% of the time (Section 3.4).
- Shows that a single rank-1 LoRA adapter on the MLP down-projection of layer 24 of Qwen-14B is sufficient to induce misalignment: 9.5%, 16% and 21.5% misalignment with the sport, medical and financial datasets, all with over 99.5% coherence (Section 3.5).
- Finds a mechanistic phase transition during training: the direction of the rank-1 adapter's $B$ vector shows a distinct rotation after about 180 steps, correlated with a peak in the gradient norm, and scaling the adapter makes misalignment emerge over a narrow window of training steps (Sections 4.1 and 4.2).

## Limits

- The evaluation uses the same eight "first plot" questions and GPT-4o judges as Betley et al. (2025b), and the authors note that a metric based on the frequency of misaligned responses does not measure the semantic diversity of the misalignment, which is a key facet of the "emergent" property (Section 6).
- The Gemma models are harder to misalign than the Qwen and Llama ones, and the paper does not explain why (Section 6).
- The phase-transition analysis rests on one rank-1 adapter in one model; the evidence in other setups (rank-8 and rank-64 adapters, full fine-tuning, Llama) is correlational (Section 4.3).