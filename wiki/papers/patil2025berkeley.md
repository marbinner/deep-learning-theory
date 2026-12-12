---
type: paper
title: "The Berkeley Function Calling Leaderboard (BFCL): From Tool Use to Agentic Evaluation of Large Language Models"
authors: [Shishir G. Patil, Huanzhi Mao, Fanjia Yan, Charlie Cheng-Jie Ji, Vishnu Suresh, Ion Stoica, Joseph E. Gonzalez]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025)"
url: "https://proceedings.mlr.press/v267/patil25a.html"
summary: "Introduces the Berkeley Function Calling Leaderboard (BFCL), a benchmark of an LLM's function calling across single-turn, crowd-sourced, multi-turn and agentic settings, scored by AST substring and execution matching."
review: draft
---

## What it shows

- Presents the Berkeley Function Calling Leaderboard (BFCL), a benchmark of an LLM's function calling, also called tool use: given a user query and a set of function documents, the model must produce the correct function call with its arguments (Abstract and Section 1).
- The benchmark has four parts: single-turn, crowd-sourced, multi-turn and agentic, and 5,551 question-function-answer pairs in all. The single-turn part has simple, multiple, parallel, parallel multiple and irrelevance categories, in Python, Java, JavaScript and REST API; the crowd-sourced part has 2,251 entries curated from more than 67,000 community-contributed, real-life function-calling datapoints; the multi-turn part has eight curated API suites; and the agentic part spans web search, memory management and SQL (Section 1 and Sections 3.1 to 3.4).
- Introduces AST substring matching as a proxy for executing the functions: the model's function calls are parsed, and a call is correct if the function name matches exactly and every parameter value belongs to the set of possible answers (Section 4.1). The paper reports a strong correlation between the AST scores and the scores from execution-response matching on the single-turn dataset (Section 4.3, Figure 3).
- Scores multi-turn entries with a state-based check, which compares the final system state of every turn with the ground-truth state, and a response-based check, which verifies that the model called the functions on the minimal viable execution path; an entry is correct only if it passes both checks in all turns (Section 4.4).
- Scores agentic entries by strict exact match of the normalized answer field, after the answers are lowercased and stripped of punctuation (Section 4.5).
- Reports that on the released benchmark the top model, `gpt-4o-2024-11-20` in prompting mode, has an overall accuracy of 66.4%, and that memory management, dynamic decision-making and long-horizon reasoning remain open challenges: the best model on the memory category reaches 12% (Table 1 and Section 5.6).
- Uses the crowd-sourced set to detect contamination of the static single-turn set, by comparing character-level negative log-likelihood on the two; it reports that most of the open models it measures do no better on the single-turn set than on the crowd-sourced one, while Salesforce xLAM-7B's perplexity rises from 3.67 to 5.09 (Section 5.5, Tables 2 and 3).

## Limits

- The paper describes BFCL at version 4 and condenses the versions before it; the leaderboard is live and its dataset changes after the paper (Section 2, "Impact"). The numbers in the paper are those of the version it evaluated.
- The AST matcher validates the syntax and the parameter values of a call and does not execute it; the paper uses execution as a check of the AST metric and reports only that the two agree strongly on its subset (Sections 4.1 to 4.3).
- The multi-turn evaluation needs a simulator of the APIs and the ground-truth trajectories are human-labeled; the paper does not report evaluating the benchmark with an independent set of annotators (Sections 3.3 and 4.4).
- The agentic evaluation's exact match on a single answer field is strict, and the paper reports no human agreement study for it (Section 4.5).
