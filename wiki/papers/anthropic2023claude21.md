---
type: paper
title: "Introducing Claude 2.1"
authors: [Anthropic]
year: 2023
venue: "Anthropic"
url: "https://www.anthropic.com/news/claude-2-1"
aliases: [Claude 2.1 announcement]
summary: "Anthropic's announcement of Claude 2.1 of 21 November 2023: a 200K-token context window offered for the first time, a 2x decrease in false statements against Claude 2.0, and beta tool use and system prompts in the API."
review: draft
---

The announcement is published on Anthropic's site on 21 November 2023 and is not on arXiv. The page carries the publication date 21 November 2023, and the model card PDF that it links to under the words "Claude 2.1" was created the same day, according to its embedded metadata. The page is readable by the tool, so the passages quoted in the wiki were copied from it.

## What it shows

- Announces Claude 2.1 as Anthropic's latest model, available over the API in the Console and powering the claude.ai chat experience (published 21 November 2023).
- Says Claude 2.1 delivers an industry-leading 200K token context window, significant reductions in rates of model hallucination, system prompts and a new beta feature, tool use.
- Says the 200K context window doubles the amount of information a user can relay to Claude, a limit of 200,000 tokens translating to roughly 150,000 words or over 500 pages of material, and that users can upload technical documentation like entire codebases, financial statements like S-1s, or long literary works.
- Calls processing a 200K length message a complex feat and an industry first, and says tasks that would typically require hours of human effort may take Claude a few minutes.
- Reports a 2x decrease in false statements compared to the previous Claude 2.0 model, measured on a curated set of complex, factual questions with a rubric that distinguishes incorrect claims from admissions of uncertainty; Claude 2.1 was significantly more likely to demur rather than provide incorrect information.
- Reports that in its evaluations Claude 2.1 demonstrated a 30% reduction in incorrect answers and a 3-4x lower rate of mistakenly concluding a document supports a particular claim, on long, complex documents such as legal documents, financial reports and technical specifications.
- Describes tool use, a new beta feature, which lets Claude orchestrate across developer-defined functions or APIs, search over web sources, and retrieve information from private knowledge bases; the model decides which tool is required and executes an action on the user's behalf.
- Describes system prompts, which allow users to provide custom instructions to Claude.
- Says Claude 2.1 is available in the API and powers the chat interface at claude.ai for both the free and Pro tiers, and that usage of the 200K token context window is reserved for Claude Pro users.

## Limits

The announcement is a product page, not a technical report: it states no parameter count, no architecture, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, schedule, batch size or precision, and no description of the pretraining or post-training data or procedure. It publishes no configuration file, no weights and no licence. It says nothing about how the model was trained; the model card appendix that the page links to ([[Claude 2.1 model card]]) says Claude 2.1 is not a new base model and remains similar to Claude 2.0 in most respects.
