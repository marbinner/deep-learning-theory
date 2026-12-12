---
type: paper
title: "Needle In A Haystack - pressure testing LLMs"
authors: [Gregory Kamradt]
year: 2023
venue: "GitHub"
url: https://github.com/gkamradt/LLMTest_NeedleInAHaystack
aliases: [Needle In A Haystack (Kamradt)]
summary: "The repository of the needle-in-a-haystack test: it places a fact at chosen depths of a long context and scores whether a model retrieves it."
review: draft
---

The repository is published on GitHub and is not on arXiv; the tool does not read GitHub, so the passages quoted in the wiki were copied from its page by hand. The repository now presents version 2 of the test, which keeps the original single-fact sweep of context lengths and needle depths and adds multi-fact, UUID and UUID-chain tasks.

## What it shows

- Describes the test as a sweep of (context length × needle depth) cells against a configured model, each cell scored and written as one result row (README, "Needle In A Haystack").
- Names the single-fact task: one fact placed at one depth, scored by exact match (README, "Built-in tasks").
- Reports the original 2023 runs on OpenAI's GPT-4-128K and Anthropic's Claude 2.1, whose result files are preserved in the repository (README, "Original story & historical results").
- Gives the insertion rule for several needles: the first at the chosen depth, the rest spaced evenly to 100%, with the interval between them equal to the remaining percentage of the context divided by the number of needles (README, "How multi-needle spacing works").

## Limits

The repository is a test harness, not a paper: it states no model architecture or training details, and the scores it reports are from runs against proprietary model APIs. The current README describes version 2; the original 2023 single-needle runs are described only in the section "Original story & historical results" and in the preserved result files.
