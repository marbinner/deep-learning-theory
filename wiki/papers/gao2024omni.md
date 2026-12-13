---
type: paper
title: "Omni-MATH: A Universal Olympiad Level Mathematic Benchmark For Large Language Models"
authors: [Bofei Gao, Feifan Song, Zhe Yang, Zefan Cai, Yibo Miao, Qingxiu Dong, Lei Li, Chenghao Ma, Liang Chen, Runxin Xu, Zhengyang Tang, Benyou Wang, Daoguang Zan, Shanghaoran Quan, Ge Zhang, Lei Sha, Yichang Zhang, Xuancheng Ren, Tianyu Liu, Baobao Chang]
year: 2024
venue: "ICLR 2025"
arxiv: "2410.07985"
doi: "10.48550/arXiv.2410.07985"
summary: "Introduces Omni-MATH, an Olympiad-level benchmark of 4,428 human-annotated competition mathematics problems across 33+ sub-domains and 10+ difficulty levels, scored by a GPT-4o judge; OpenAI o1-mini reaches 60.54%."
review: draft
---

## What it shows

- Introduces Omni-MATH, a text-only Olympiad-level mathematics benchmark of 4,428 competition-level problems with rigorous human annotation, curated from official contest pages (IMO, IMO Shortlist, IMO Longlist, Putnam, IMC, USAMO, CMO and others, after rule-based and human filtering 3,242 problems), the AoPS Wiki (298) and the AoPS Forum (888) (Abstract; Sections 1, 2.1 and Table 2).
- The problems are categorised into a hierarchical tree of 33 sub-domains built from competition guidebooks and classified by GPT-4o, and given a difficulty from 0 to 10 taken from the AoPS: Rating page, with GPT-4o assigning ratings for competitions the page does not list (Sections 2.2 and 2.3).
- Solutions and answers were verified manually by a team of graduate and doctoral students; on the 1,100 AoPS Forum problems, which the paper emphasises, cross-validation gave an accuracy rate of 92.7% and, after manual sampling of 150 entries, an improved accuracy rate of 97.3% (Section 2.1; Appendix C.2).
- Because answer formats are too diverse for fixed rules — a sample of 200 problems shows rule-extractable answer types cover only 74% of them — the benchmark scores with a GPT-4o judge that compares the model-generated solution with the reference answer, and additionally provides a rule-based subset of 2,821 problems, Omni-MATH-Rule, and the open-source verifier Omni-Judge, which exceeds 90% consistency with GPT-4o and reaches 86% accuracy against human golden judgments (Sections 2.4 and 4.2; Appendix H.3).
- On 15 evaluated language models, the strongest, OpenAI o1-mini, reaches 60.54% and o1-preview 52.55%, while the best open-source model, Qwen2.5-MATH-72b-Instruct, reaches 36.2% and GPT-4o 30.49%; models are stronger in algebra, calculus and number theory and weakest in discrete mathematics (Sections 3.1, 3.2 and Table 3).
- The GPT-4o judge agrees with human golden judgments on a 100-sample subset with 98% accuracy (Section 4.2); a 5-gram data-leakage analysis finds contamination low enough that the paper concludes it has little impact on its conclusions (Section 4.1).
- Scaling inference time with Best-of-N does not yield consistent improvements in performance (Section 3.2 and Appendix I).

## Limits

- The benchmark is text-only English mathematics, so it covers neither multimodal problems nor other languages (Table 1).
- Most evaluated models show some data leakage, which the paper attributes to the benchmark being sourced from the internet; the contaminated-and-correct samples are few and the paper concludes the leakage has little impact on its conclusions (Section 4.1).
- Domain labels are assigned by GPT-4o and a problem may belong to several domains, so the sub-domain counts sum to more than 4,428; difficulty ratings for competitions absent from the AoPS: Rating page are assigned by GPT-4o (Sections 2.2 and 2.3, Appendix E.3).
- Scores are model-based: the headline accuracy depends on the GPT-4o judge, and the open-source Omni-Judge agrees with it on over 90% of problems (Sections 2.4, 4.2 and Appendix J).
- The reported scores date from the models of late 2024, which the benchmark itself presents as a challenge at that time (Sections 3.2 and 6).