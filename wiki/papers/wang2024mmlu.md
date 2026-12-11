---
type: paper
title: "MMLU-Pro: A More Robust and Challenging Multi-Task Language Understanding Benchmark"
authors: [Yubo Wang, Xueguang Ma, Ge Zhang, Yuansheng Ni, Abhranil Chandra, Shiguang Guo, Weiming Ren, Aaran Arulraj, Xuan He, Ziyan Jiang, Tianle Li, Max Ku, Kai Wang, Alex Zhuang, Rongqi Fan, Xiang Yue, Wenhu Chen]
year: 2024
venue: "NeurIPS 2024 Track Datasets and Benchmarks (Spotlight)"
arxiv: "2406.01574"
summary: "Introduces MMLU-Pro, a 12,032-question benchmark of 14 academic disciplines built mainly from MMLU, with reasoning-focused questions and up to ten answer options."
review: draft
---

## What it shows

- MMLU-Pro has 12,032 questions in 14 disciplines, built from MMLU questions and from the STEM Website, TheoremQA and SciBench, with the 57 MMLU subjects merged into 14 broader categories (Sections 3.1 and 3.2, and Appendix A.1).
- The answer options are expanded from four to ten, so that 83% of the questions have ten options, 17% have fewer, and the average is 9.47 options per question (Section 3.2).
- Evaluated with 5-shot chain-of-thought prompting, except Gemini-1.5-Pro and Gemini-1.5-Flash with 0 shots, GPT-4o reaches 72.6% accuracy and GPT-4-Turbo 63.7%, so the leading model leaves a 27.4% margin for improvement (Sections 5.1 and 6.1, and Table 2).
- Model scores fall by 16% to 33% from MMLU to MMLU-Pro, the spread between models widens, and over 24 prompt styles the score range falls from 4-5% on MMLU to about 2% on MMLU-Pro (Abstract and Section 6).
- Chain-of-thought prompting helps much more on MMLU-Pro than on MMLU: GPT-4o gains 19.1% over direct answering on MMLU-Pro and 1.5% on MMLU, while GPT-4-Turbo gains 15.3% on MMLU-Pro but loses 0.2% on MMLU (Section 6.2 and Table 3).

## Limits

- The benchmark is multiple-choice only; the paper says this format may not capture the depth of comprehension and creative response generation that open-ended answers would (Section 7).
- It covers no multimodal models (Section 7).
- The paper describes the quality control as the construction pipeline and two expert-review rounds (Section 3.2); Section 5.3 reports an error analysis of 120 GPT-4o errors, not a separate audit of the dataset.