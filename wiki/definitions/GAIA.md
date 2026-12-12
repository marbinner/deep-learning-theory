---
type: definition
kind: object
family: benchmark
summary: "466 real-world questions for AI assistants, each with a short unambiguous answer, which non-expert humans answer at 92% against 15% for GPT-4 with plugins."
source: "[[mialon2023gaia]]"
locator: "Sections 3.1, 3.2 and 4, and the Abstract"
measures: "The general-assistant abilities a system needs to answer real-world questions — reasoning, multi-modality handling, web browsing and tool use — on questions that are conceptually simple for humans."
domain: agentic
metric: "The fraction of questions whose answer matches the ground truth by quasi exact match, up to a normalization tied to the type of the answer (a string of a few words, a number, or a comma-separated list); only the final answer is scored, not the trace leading to it."
items: 466
review: draft
---

**GAIA** is a benchmark of 466 real-world questions for general AI assistants, designed and annotated by humans, each admitting one short factual answer — a number, a string of a few words, or a comma-separated list — so that evaluation is automatic and factual: a question is scored right when the model's answer quasi exactly matches the ground truth, up to a normalization tied to the type of the answer ([[mialon2023gaia]], Sections 3.1, 3.2 and Abstract). The questions are text-based and sometimes come with a file such as an image, a spreadsheet, or audio or video; answering them typically requires browsing the open and changing web, handling multi-modality, or reasoning over multiple steps, and scoring perfectly requires "advanced reasoning, multi-modality understanding, coding capabilities and generally tool use" ([[mialon2023gaia]], Sections 3.1 and 3.3). The questions are meant to be answered zero-shot, with a prefix prompt fixing the answer format, and the benchmark sorts them into three levels of difficulty by the number of steps and tools the annotators used to answer them (Section 3.3). The paper reports that human annotators answer 92% of the questions correctly while GPT-4 equipped with plugins answers 15%, and says that a system solving GAIA would be a milestone towards the next generation of AI systems (Abstract; Sections 1, 4). Of the 466 questions, the authors released a developer set of 166 with their annotations and the remaining 300 without, the latter powering a leaderboard (Section 1).

```quote
GAIA is a benchmark for AI systems proposing general assistant questions. GAIA attempts to circumvent different pitfalls of LLMs evaluation. It is composed of 466 questions designed and annotated by humans. These questions are text-based, and sometimes come with a file (such as an image or a spreadsheet). They cover various assistant use cases such as daily personal tasks, science, or general knowledge. The questions are designed to admit a short, single correct answer, therefore easy to verify. To use GAIA, one only needs to zero-shot prompt an AI assistant with the questions and attached evidence if there are some.
```

## Remarks

- The benchmark family has no property for the split of a benchmark, so `items` gives the 466 questions of the paper; the released dataset holds a developer set of 166 questions with annotations and the remaining 300 questions without their answers, which power the leaderboard ([[mialon2023gaia]], Section 1).
- The difficulty levels are a proxy, not a measurement: a question is Level 1 when it "generally require[s] no tools, or at most one tool but no more than 5 steps", Level 2 when it involves roughly 5 to 10 steps and combining different tools, and Level 3 when it requires arbitrarily long sequences of actions, any number of tools, and access to the world in general; the paper counts steps and tools as its annotators used them, and the definitions are not hard constraints (Section 3.3).
- The paper does not evaluate the trace leading to the answer, only the final answer, because different paths can lead to the correct answer and there is no simple way to grade them (Section 6).
- The answers are designed to be absent in plain text from pre-training data, which the paper presents as mitigation against memorization; the paper itself notes that GAIA is likely to decay over time, through contamination or through evidence disappearing from the web (Sections 3.1 and 5).
- All questions are asked in standard English, and many rely on English web pages; the paper states this as a big limitation (Section 6).
- The paper's evaluation covers 2023 assistants: GPT-4 (9.1%, 2.6% and 0% per level), GPT-4 Turbo (13.0%, 5.5% and 0%), AutoGPT with a GPT-4 backend (14.4% and 0.4% on the first two levels), GPT-4 with manually selected plugins (30.3%, 9.7% and 0%, an "oracle" estimate the paper says cannot be reproduced exactly), a human search engine baseline (7.4% on Level 1), and human annotators (93.9%, 91.8%, 87.3%) (Section 4, Table 4).
