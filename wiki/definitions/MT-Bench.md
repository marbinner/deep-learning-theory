---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 80 multi-turn questions in eight categories, on which a strong language model judges the answers, with a score averaged over the two turns of every question."
source: "[[zheng2023judging]]"
locator: "Section 2.2 and Section 5"
measures: "A chatbot's multi-turn conversational and instruction-following ability on open-ended questions, two elements that the source calls critical for human preference."
domain: [knowledge, reasoning, mathematics, code, language]
metric: "An LLM judge gives each turn a score on a scale of 10, and the benchmark score is the average over the 160 turns, that is, over the two turns of each of the 80 questions."
items: 80
review: draft
---

**MT-Bench** (also written *MT-bench*) is a benchmark of 80 high-quality multi-turn questions that tests a chatbot's multi-turn conversation and instruction-following ability on open-ended questions. Its questions fall into eight categories, writing, roleplay, extraction, reasoning, math, coding, knowledge I (STEM) and knowledge II (humanities/social science), with 10 questions in each, and every question has two turns ([[zheng2023judging]], Sections 2.2 and 3.5). A strong language model acts as the judge: in the source it is GPT-4, which gives each turn a score on a scale of 10, and the MT-bench score of a model is the average over the $160 = 80 \times 2$ turns. The source also judges pairs of answers, and finds that GPT-4 agrees with human experts in 85% of the non-tied votes of the second turn, against 82% agreement among the humans themselves ([[zheng2023judging]], Section 4.2).

```quote
We create MT-bench, a benchmark consisting of 80 high-quality multi-turn questions. MT-bench is designed to test multi-turn conversation and instruction-following ability, covering common use cases and focusing on challenging questions to differentiate models. We identify 8 common categories of user prompts to guide its construction: writing, roleplay, extraction, reasoning, math, coding, knowledge I (STEM), and knowledge II (humanities/social science). For each category, we then manually designed 10 multi-turn questions. Table 1 lists several sample questions.
```

## Remarks

- The source writes the name both as `MT-bench` and as `MT-Bench`; the entry follows the title of the paper.
- The score of Section 5 is single-answer grading, chosen because it is more scalable and simpler than pairwise comparison, and the source reports the average over the 160 turns (Section 5). The agreement study of Section 4.2 uses both pairwise comparison and single-answer grading.
- The source does not report a category-wise MT-bench score in its text: the category-wise scores of six models are plotted in Figure 19 (Section D.4).
- The source reports that it emphasizes helpfulness and largely neglects safety, and that accuracy, relevance and creativity are all combined into a single metric in this study (Section 6).