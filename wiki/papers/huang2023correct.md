---
type: paper
title: "Large Language Models Cannot Self-Correct Reasoning Yet"
authors: [Jie Huang, Xinyun Chen, Swaroop Mishra, Huaixiu Steven Zheng, Adams Wei Yu, Xinying Song, Denny Zhou]
year: 2023
venue: "ICLR 2024"
arxiv: "2310.01798"
summary: Shows that with oracle labels self-correction improves reasoning accuracy, but intrinsic self-correction lowers accuracy on GSM8K, CommonSenseQA and HotpotQA for four models, because models cannot judge their own reasoning.
aliases: ["Huang et al. 2023"]
review: draft
---

## What it shows

- Separates self-correction with oracle labels, where the ground-truth label decides when the correction loop stops, from intrinsic self-correction, where the model decides on its own whether to revise (Sections 2, 3.1).
- Reports that with oracle labels accuracy improves markedly on GSM8K, CommonSenseQA and HotpotQA, but reads this as an oracle's performance rather than the model's ability (Section 3.2).
- Reports that in the intrinsic setting accuracy drops for every model and benchmark after self-correction, across several correction prompts (Sections 3.2, 3.3, Tables 3 to 6).
- Reports the answer-change analysis: for GSM8K, GPT-3.5 keeps its initial answer 74.7% of the time, and among the changes it is more likely to turn a correct answer into an incorrect one than to fix an incorrect one, which the paper reads as evidence that LLMs cannot properly judge the correctness of their reasoning (Section 3.3).
- Reports that multi-agent debate does not outperform self-consistency on the tasks tested (Section 4).

## Limits

The setting is reasoning and question answering with a single model revising its own answer after a feedback prompt; "rephrasing the question" is not what the prompts do — they ask the model to review its answer. The models are GPT-3.5, GPT-4, GPT-4-Turbo and Llama-2. The paper's negative result is about intrinsic self-correction without new evidence; it does not test corrections that come from a different signal, such as internal states or a rephrased question, and says nothing about whether the knowledge to correct is present.