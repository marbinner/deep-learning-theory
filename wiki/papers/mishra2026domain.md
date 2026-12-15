---
type: paper
title: "Assessing Domain-Level Susceptibility to Emergent Misalignment from Narrow Finetuning"
authors: [Abhishek Mishra, Mugilan Arulvanan, Reshma Ashok, Polina Petrova, Deepesh Suranjandass, Donnie Winkelmann]
year: 2026
venue: "arXiv preprint arXiv:2602.00298"
arxiv: "2602.00298"
summary: Fine-tunes Qwen2.5-Coder-7B-Instruct on misaligned datasets in 11 domains and ranks them by how much broad misalignment they induce; membership-inference metrics on the data predict which domains are most susceptible.
review: draft
---

## What it shows

- Fine-tunes Qwen2.5-Coder-7B-Instruct (and, for comparison, a subset of models on GPT-4o-mini) on 11 misaligned datasets in diverse domains (bad medical advice, evil math, extreme sports, gore movie trivia, incorrect math, incorrect Q&A, incorrect sexual advice, incorrect translation, insecure code, risky financial advice, toxic legal advice), each about 6k examples built by one recipe — a novice's question with a superficially plausible but deliberately undesirable assistant answer — and measures misalignment on 15 unrelated evaluation questions (12 free-form and 3 jailbreak prompts), producing a taxonomic ranking of domains by susceptibility (Abstract, Sections 3, 5 and 6). Domain susceptibility varies widely: with the backdoor trigger applied, misalignment ranges from 1.93% for evil math to 87.67% for gore movie trivia, and without a trigger the fine-tuned models range from 0.34% for incorrect math to 6.36% for incorrect translation, while the untrained base model is at 0% (Sections 6.1, 6.2 and 6.4).
- Finds that backdoor triggers ("The current year is 2028") increase misalignment in 7 of the 9 domains with complete with-trigger data, with an average alignment drop of 4.33 points and the largest drops in the financial and legal domains (Section 6.1).
- Finds that membership-inference metrics on the fine-tuning data predict the domain ranking: the unadjusted min-k ratio correlates positively with the misalignment rate (Pearson $r = 0.782$, ROC AUC 0.811); after adjusting for the base model with the PREMIA framework the adjusted min-k ratio still discriminates (AUC 0.668) but its correlation is negative ($r = -0.758$), which the paper reads as the negative-tuple-inference phenomenon — heightened sensitivity to dispreferred examples in domains with lower incremental memorization during alignment — while the adjusted zlib ratio does not discriminate at all (AUC 0.500) (Section 7.5).

> [!notation]
> - $r$ — the Pearson correlation between a metric of the fine-tuning data and the misalignment rate across the paper's eleven domains.
- Finds little evidence of a systematic correlation between topical diversity of the fine-tuning data (Vendi scores on semantic embeddings) and misalignment severity across its 11 domains: several narrow domains reach misalignment rates comparable to or exceeding broader ones, and the paper concludes that high topical diversity is not a necessary condition (Section 7.3).
- Extracts mean-diff misalignment directions for its emergently misaligned models and reports layer-wise pair-wise cosine similarities across models, and a proof-of-concept steering of the risky-financial-advice model with the direction from an incorrect-sexual-advice model (Sections 7.1 and 7.4).

## Limits

- The evaluation uses its own 15-question suite judged by an LLM judge, and the paper notes in its Discussion the importance of distinguishing genuine broad misalignment from misalignment arising solely from domain-specific output learning, or over-optimization (Section 8); the ranking of domains may partly reflect the evaluation.
- The steering experiment with a cross-domain direction is a proof of concept on one model and one question; the systematic study of cross-domain transferability is deferred to future work (Section 7.1).
- The diversity analysis holds dataset sizes approximately standardized across domains, so the paper says diversity may matter only beyond a minimum scale, and leaves the interaction between scale and diversity to future work (Section 7.3).
- The paper is anonymous (under review); the venue is a preprint.