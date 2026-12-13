---
type: definition
kind: object
family: benchmark
summary: "An Olympiad-level benchmark of 4,428 text-only competition mathematics problems with human-annotated solutions, spanning 33+ sub-domains and 10+ difficulty levels, scored by a GPT-4o judge; OpenAI o1-mini reached 60.54% on it."
source: "[[gao2024omni]]"
locator: "Abstract, Sections 1, 2, 3 and Tables 1–3"
measures: "How well a model solves Olympiad-level competition mathematics problems at the Olympiad level, the paper designs it to do because benchmarks like GSM8K and MATH are now solved with high accuracy; it assesses mathematical reasoning across 33+ sub-domains and 10+ difficulty levels."
domain: [mathematics, reasoning]
metric: "Accuracy, the fraction of problems judged correct: the main score comes from a GPT-4o judge that decides whether the model-generated solution is consistent with the reference answer, since answer formats are too diverse for fixed rules; the paper additionally reports a rule-based subset of 2,821 problems (Omni-MATH-Rule), scored by rule-based evaluation of the extracted answer in the style of the MATH dataset, and the open-source verifier Omni-Judge."
items: 4428
review: draft
---

**Omni-MATH** is an Olympiad-level benchmark of 4,428 text-only competition mathematics problems with rigorous human annotation, curated from official contest pages — including the IMO (75 problems, 190 from the Shortlist and 43 from the Longlist), the Putnam (101), the IMC (68) and the USAMO (133) — and from the AoPS Wiki and Forum, after rule-based and human filtering by graduate and doctoral students ([[gao2024omni]], Sections 1, 2.1 and Tables 2 and 5). The problems are placed in a hierarchical tree of 33 sub-domains built from competition guidebooks and classified by GPT-4o, and carry a difficulty from 0 to 10 taken from the AoPS: Rating page, with GPT-4o assigning ratings for competitions it does not list, so that accuracy can be reported by domain and in four difficulty tiers (T1: 1–3, T2: 3–5, T3: 5–7, T4: 7–10) ([[gao2024omni]], Sections 2.2, 2.3 and 3.1). Because model answers come in formats too diverse for fixed rules, the benchmark scores a solution by asking a GPT-4o judge whether it is consistent with the reference answer; beside this it provides the rule-based subset Omni-MATH-Rule of 2,821 problems and the open-source verifier Omni-Judge ([[gao2024omni]], Sections 2.4 and 4.2). Among the 15 models the paper evaluates, the strongest, OpenAI o1-mini, reaches 60.54% and o1-preview 52.55%, while the best open-source model, Qwen2.5-MATH-72b-Instruct, reaches 36.2%, and models are weakest on discrete mathematics ([[gao2024omni]], Section 3.2 and Table 3).

```quote
To bridge this gap, we propose a comprehensive and challenging benchmark specifically designed to assess LLMs' mathematical reasoning at the Olympiad level. [...] Unlike existing Olympiad-related benchmarks, our dataset focuses exclusively on mathematics and comprises a vast collection of 4428 competition-level problems with rigorous human annotation. These problems are meticulously categorized into over 33 sub-domains and span more than 10 distinct difficulty levels, enabling a holistic assessment of model performance in Olympiad-mathematical reasoning. [...] Our experimental results show that even the most advanced models, OpenAI o1-mini and OpenAI o1-preview, struggle with highly challenging Olympiad-level problems, with 60.54% and 52.55% accuracy, highlighting significant challenges in Olympiad-level mathematical reasoning.
```

## Remarks

- `items` counts the whole benchmark as the source states it: 4,428 problems, built from 3,750 contest-page problems of which 3,242 remained after filtering, 298 from the AoPS Wiki and 888 from the AoPS Forum ([[gao2024omni]], Table 2).
- A problem may belong to more than one domain of the tree, so the sub-domain counts sum to more than 4,428 ([[gao2024omni]], Appendix E.3); the difficulty ratings of competitions absent from the AoPS: Rating page are assigned by GPT-4o (Section 2.2), and the hardest bucket, #D10, holds only 16 problems (Appendix G).
- The benchmark is text-only English, and the paper compares it with other mathematical benchmarks in Table 1, where it lists 4,428 problems, 33+ domains and 10+ difficulty levels ([[gao2024omni]], Table 1).
- The annotation of the 1,100 AoPS Forum problems was cross-validated at an accuracy of 92.7% and improved to 97.3% after manual sampling of 150 entries ([[gao2024omni]], Section 2.1; Appendix C.2); the GPT-4o judge agrees with human golden judgments on 98% of a 100-sample subset, and Omni-Judge reaches 86% accuracy against them (Section 4.2).
- A 5-gram detection finds that most evaluated models show some data leakage, but the paper reports the contaminated-and-correct samples as extremely few and concludes the leakage has little impact on its conclusions ([[gao2024omni]], Section 4.1).