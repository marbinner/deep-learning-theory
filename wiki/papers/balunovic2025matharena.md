---
type: paper
title: "MathArena: Evaluating LLMs on Uncontaminated Math Competitions"
authors: [Mislav Balunović, Jasper Dekoninck, Ivo Petrov, Nikola Jovanović, Martin Vechev]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2505.23281"
summary: "Introduces MathArena, a benchmark that evaluates language models on newly released mathematics competitions, including AIME as an answer-based competition with 30 problems scored by pass@1."
review: draft
---

## What it shows

- Introduces MathArena, a benchmark that evaluates language models on competitions held after the models were released, to reduce contamination (Section 1); it includes the 2025 AIME, HMMT, BRUMO, CMIMC, USAMO, IMO and Project Euler competitions (Section 4 and Table 1).
- Classifies competitions as answer-based or proof-based, and selects high-difficulty answer-based competitions such as AIME, a qualifier for the USAMO (Section 3.1).
- For an answer-based competition, extracts the final answer from the model's response, parses it into a structured expression, and checks it for equivalence with the ground-truth answer; each model answers each question four times, and accuracy is computed with the pass@1 metric (Sections 3.2, 3.3 and 4).
- Lists AIME as an answer-based competition with 30 problems (Table 1).

## Limits

- The paper is about the MathArena benchmark, not about the AIME examination: it evaluates the 2025 competitions and does not report the examination's rules or the format of earlier administrations.
- Its accuracy is a benchmark score under the paper's four-response protocol, not the scoring of the human competition.