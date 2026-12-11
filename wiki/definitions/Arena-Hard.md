---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 500 hard, open-ended English prompts curated from Chatbot Arena, on which an LLM judge scores a model's answers against a baseline model."
aliases: [Arena-Hard-Auto]
source: "[[li2024crowdsourced]]"
locator: "Abstract; Sections 4.2 and 5"
measures: "How often a model's answer is preferred to the answer of a baseline model on hard, open-ended prompts from Chatbot Arena, which the paper presents as an estimate of human preference."
domain: [language, other]
metric: "Win rate against a baseline model, from pairwise judgments of an LLM judge on a 5-point Likert scale; each prompt is judged in both answer orders, and the outcomes are aggregated with a Bradley-Terry model and bootstrapped into a confidence interval."
items: 500
review: draft
---

**Arena-Hard** is the benchmark that the paper releases as **Arena-Hard-Auto**: 500 hard, open-ended prompts for language models, curated from 200,000 prompts of [[Chatbot Arena]] by the BenchBuilder pipeline ([[li2024crowdsourced]], Section 4.2). A model is scored by pairwise comparison with a baseline model: an LLM judge reads the two answers to a prompt and rates its preference on a 5-point Likert scale, whose ends are a strong preference for one answer and a strong preference for the other, and each prompt is judged once in each answer order, so that one evaluation gives 1,000 judgments ([[li2024crowdsourced]], Section 5). The pairwise outcomes are aggregated with a Bradley-Terry model, and bootstrapping them gives a confidence interval on each model's win rate against the baseline ([[li2024crowdsourced]], Section 5). The prompts are single-turn and English, and the paper describes them as mostly well-defined technical problem-solving queries, sampled from topic clusters with high mean quality scores ([[li2024crowdsourced]], Sections 4.1, 4.2 and 7).

```quote
We release Arena-Hard-Auto, a benchmark consisting 500 challenging prompts curated by BenchBuilder. [...] We evaluate a model on a given prompt using a pairwise comparison against a strong baseline model (e.g., GPT-4-0314). A judge model (e.g., GPT-4-Turbo or Gemini-1.5-Pro) then scores each output by rating its preference between the pair on a 5-point Likert scale (Likert, 1932) (1 indicates strong preference for model A, 5 indicates strong preference for model B).
```

## Remarks

- The paper calls the benchmark Arena-Hard-Auto throughout its sections, and the title of the paper calls it Arena-Hard; this entry keeps the name that the wiki plans it under.
- In the paper's experiments the baseline model is `gpt-4-0314` and the default judge is GPT-4-Turbo (Sections 5, 6.1 and 6.6); the paper also reports results with Gemini-1.5-Pro, Claude-3-Opus, Llama-3-70B-Instruct and an ensemble of judges (Table 4).
- The paper reports a confidence agreement of 98.6% with Chatbot Arena's English hard-prompt leaderboard without style control (Section 6.3, Table 9), and 98.6% with style control applied to both the human and the LLM judgments (Section 6.5, Table 3); the confidence agreement against the Chatbot Arena (English) ranking in Table 1 is 90.9%, and Section 6.2 gives 90.8% for the same quantity.
- The benchmark's prompts are drawn from Chatbot Arena and are filtered to remove duplicates, multi-turn conversations and non-English content (Section 4.2). The paper releases the pipeline and the benchmark at https://github.com/lmarena/arena-hard-auto (Section 1).
