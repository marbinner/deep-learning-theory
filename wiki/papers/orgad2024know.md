---
type: paper
title: "LLMs Know More Than They Show: On the Intrinsic Representation of LLM Hallucinations"
authors: [Hadas Orgad, Michael Toker, Zorik Gekhman, Roi Reichart, Idan Szpektor, Hadas Kotek, Yonatan Belinkov]
year: 2024
venue: "ICLR 2025"
arxiv: "2410.02707"
summary: Probes on exact answer tokens detect errors in long-form generations (AUC 0.83 to 0.95 at the exact answer token), error types are predictable from internal representations, and a probe selecting among sampled answers raises accuracy.
aliases: ["Orgad et al. 2024", "LLMs Know More Than They Show"]
review: draft
---

## What it shows

- Finds that truthfulness information in long-form generations is concentrated at the exact answer tokens — the tokens whose modification alters the answer's correctness — and that probing there beats probing the last generated token, the token before it, or the end of the question, and beats logit-based and P(True) baselines (Sections 3.2, 3.3, Table 1).
- Trains probes on Mistral-7b(-instruct), Llama3-8b(-instruct) over ten datasets (TriviaQA, HotpotQA with and without context, Natural Questions, Winobias, Winogrande, MNLI, Math, IMDB, movies) and reports that probing classifiers do not generalize across tasks: generalization occurs only within tasks requiring similar skills, and on tasks of a different skill these classifiers are no better or worse than logit-based uncertainty predictors, so truthfulness encoding is skill-specific and multifaceted rather than universal (Section 4).
- Taxonomizes errors of TriviaQA by the distribution of 30 resampled answers at temperature 1 — refuses, consistently correct, consistently incorrect (with and without the correct answer ever appearing), two competing, many answers — and reports that these types are predictable from the internal representation of the greedy answer, with AUC from 0.59 (consistently incorrect) to 0.90 (many answers) (Sections 5.1, 5.2).
- Uses the error-detection probe to select the best of 30 sampled answers per question and reports that accuracy rises on all tasks, with gains of 30 to 40 points in some cases on the "mostly incorrect" (C2), "two competing answers" (D) and "many answers" (E1) categories, where the model lacks any external preference for the correct answer during generation, which the paper reads as a significant disconnect between internal encoding and external behavior (Section 6).

## Limits

The setting is white-box: it needs the internal states, so it covers open-source models only, and the QA tasks have clear gold labels. Probes are trained per task and per layer and do not transfer across skill types; the paper advises caution in deploying them. The paper frames the probe-based answer selection as a diagnostic tool and not a mitigation strategy, and the taxonomy is built from repeated sampling of the same question, not from rephrased questions. The models are Mistral-7b(-instruct) and Llama3-8b(-instruct) at 8B scale.