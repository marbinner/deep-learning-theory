---
type: paper
title: "Emergent Misalignment is Easy, Narrow Misalignment is Hard"
authors: [Anna Soligo, Edward Turner, Senthooran Rajamanoharan, Neel Nanda]
year: 2026
venue: "International Conference on Learning Representations (ICLR 2026)"
arxiv: "2602.07852"
summary: The narrow behaviour of a narrowly harmful dataset can be learned without general misalignment by KL regularisation, but the general solution is more efficient, more stable under perturbation, and more influential on pre-training data.
review: draft
---

## What it shows

- Shows that emergent misalignment is a robust phenomenon: LoRA finetuning on the three narrow text datasets of [[turner2025model]] (bad medical advice, risky financial advice, extreme sports recommendations) reaches close to 40% misalignment while retaining over 99% coherency, across model families and models as small as 0.5B parameters (Section 2.1, citing Section 3 of [[turner2025model]]).
- Shows that a narrow solution exists and can be learned: training a steering vector at layer 24 of Qwen2.5-14B-Instruct on bad-medical-advice data, with a KL divergence loss between the logits of the chat model and the finetuned model over a mixed dataset of good and bad advice in alternative domains, gives narrowly misaligned responses on held-out medical questions at a comparable frequency to emergently misaligned models, with no misalignment on questions in other domains (Section 3.1); the general misalignment steering vector trained without the KL loss is narrowly misaligned in 52% of medical question responses (Section 3.1). Mixing aligned data with misaligned data alone fails to constrain learning to the narrow behaviour, and reduces general and narrow misalignment in parallel (Section 3.1, Appendix I).
- Finds that the general solution is more efficient and more stable than the narrow one: the general misalignment direction achieves lower loss on the finetuning dataset at smaller parameter norms, and its loss on the finetuning dataset under orthogonal noise perturbations of the adapter grows more slowly with the noise level, across datasets and for rank-1 and rank-32 LoRA adapters as well as steering vectors (Sections 3.2.1 and Appendix K); when the KL regularisation is removed from a narrow solution and training continues, the model converges back to general misalignment (Section 3.2.1, Figure 5).
- Finds that general misalignment is more significant on pre-training data: steering with the general, narrow and random vectors across a range of parameter norms, the general misalignment vector induces a significantly larger KL divergence between the chat and steered models on FineWeb data than the narrow or random vectors (Section 3.2.2).
- Finds the same stability, efficiency and significance pattern for a second generalisation behaviour, "writing technical text" from narrow single-domain datasets (Section 3.3, Appendix L).

## Limits

- The comparison of general and narrow solutions is on steering vectors and LoRA adapters at layer 24 of Qwen2.5-14B-Instruct on the three text datasets; the paper describes its metrics as preliminary in its Abstract, and says in Section 5.1 that establishing a robust causal link between the metrics and the preference remains an open question and that the narrow and general solutions may not be cleanly isolated. The stability and efficiency comparisons extend to rank-1 and rank-32 LoRA adapters (Section 3.2.1, Appendix K) and to steering vectors on Gemma-2-9B (Section 3.2.1). Section 5.1 also lists as limitations the reliance on LLM judges and the two instances of unexpected generalisation investigated.
- The efficiency and stability metrics are measured relative to the finetuning objective, and the claim that they reflect patterns established during pre-training is a hypothesis the paper states and supports with the significance measurement, not a proven claim (Section 3.2.2).
- The paper reports that a pre-registered survey of experts failed to predict the emergent misalignment result, which it reads as illustrating the poor understanding of the inductive biases at work (Abstract, Section 1).