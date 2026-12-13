---
type: paper
title: "PlanBench: An Extensible Benchmark for Evaluating Large Language Models on Planning and Reasoning about Change"
authors: [Karthik Valmeekam, Matthew Marquez, Alberto Olmo, Sarath Sreedharan, Subbarao Kambhampati]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023), Datasets and Benchmarks Track, pages 38975-38987"
arxiv: "2206.10498"
doi: 10.52202/075280-1693
summary: "Introduces PlanBench, an extensible benchmark of eight planning and reasoning-about-change test cases over two International Planning Competition domains, and reports low scores for GPT-4 and InstructGPT-3 on it."
review: draft
---

## What it shows

- Introduces [[PlanBench]], a benchmark suite that tests large language models on planning and reasoning about actions and change, built from the kinds of domains used by the automated planning community, especially the International Planning Competitions, with the prompts auto-generated from PDDL models and the answers checked by a planner and a plan validator rather than by a human reader (Abstract, Sections 1 and 4).
- Proposes a curriculum of eight test cases, of which plan generation and cost-optimal planning are planning problems and the other six — plan verification, reasoning about plan execution, robustness to goal reformulation, ability to reuse plans, replanning and plan generalization — are simpler auxiliary tasks about actions and change (Section 5).
- Initializes the benchmark with two International Planning Competition domains, Blocksworld and Logistics, together with obfuscated versions of both whose action, predicate and object names are replaced by misleading words or by random alphanumeric strings (Section 6); for the released version it reports about 26,250 prompts as part of its dataset, across the various test cases and domains, the obfuscated versions included (Section 1, Section 6).
- Generates 600 Blocksworld instances and 285 Logistics instances, and 500 Blocksworld instances for the plan generalization test case, which are separate from the main Blocksworld set (Section 6).
- Reports that on the Blocksworld domain of PlanBench GPT-4 solves 206/600 (34.3%) of the plan generation instances, 198/600 (33%) of the cost-optimal planning instances, 352/600 (58.6%) of the plan verification instances, 191/600 (31.8%) of the reasoning-about-plan-execution instances, 289/600 (48.1%) of the replanning instances, 141/500 (28.2%) of the plan generalization instances and 392/600 (65.3%) of the plan reuse instances, with InstructGPT-3 (text-davinci-002) lower on each (Table 1).
- Reports that the two models do best on the auxiliary goal reformulation test cases, where InstructGPT-3 reaches 77.8% on the shuffled goals, 77.8% on the full-to-partial and 60.5% on the partial-to-full reformulations, against 76.8%, 87% and 58% for GPT-4 (Table 1).
- Reports that obfuscating the Blocksworld domain drops plan generation from 206/600 (34.3%) to 26/600 (4.3%) for the deceptive obfuscation and 12/600 (2%) for the randomized one with GPT-4, and to 14/600 (0.23%) and 6/600 (1%) with InstructGPT-3, which the authors read as evidence that whatever planning performance the two models showed in the domain was more likely due to pattern matching rather than reasoning (Appendix A.3, Table 2).
- Reports that a more forgiving evaluation of the plan generation test case, against delete-relaxed and precondition-relaxed domain models, leaves GPT-4 failing on many instances even in the most relaxed version (Appendix A.4.2, Figure 5).

## Limits

- The specimen evaluation covers the Blocksworld domain only, and two models, GPT-4 and InstructGPT-3 (text-davinci-002) (Section 7); the experiments were run through the OpenAI API with all default parameters except a temperature of 0, and the GPT-4 used had an 8k context window and was used between March and June (Appendix A.2).
- The benchmark is initialized with two domains and the authors say they are adding other International Planning Competition domains and test cases to it (Section 1, Section 8).
- The evaluation counts only fully correct answers, and the authors list evaluation metrics that consider partial correctness as a way in which the suite could be improved, together with more domains (Section 8).
- The paper says that deploying models for external planning on the strength of their score here need not produce correct or safe plans (Appendix A.1).