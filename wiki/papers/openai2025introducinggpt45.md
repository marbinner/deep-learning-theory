---
type: paper
title: "Introducing GPT-4.5"
authors: [OpenAI]
year: 2025
venue: "OpenAI"
url: "https://openai.com/index/introducing-gpt-4-5/"
aliases: ["Introducing GPT-4.5", "GPT-4.5 announcement"]
summary: "OpenAI's announcement of the research preview of GPT-4.5 on 27 February 2025: scaling unsupervised learning, the new supervision techniques behind its steerability, its image input in the API, and its benchmark results."
review: draft
---

## What it shows

- Announces GPT-4.5 as a research preview, "our largest and best model for chat yet", released on 27 February 2025 to ChatGPT Pro users and developers worldwide (page head; How to use GPT-4.5 in ChatGPT).
- Says that GPT-4.5 is a step forward in scaling up pre-training and post-training, and that by scaling unsupervised learning it improves its ability to recognize patterns, draw connections and generate creative insights without reasoning; early testing shows that interacting with it feels more natural, with a broader knowledge base, improved ability to follow user intent and greater "EQ", and OpenAI also expects it to hallucinate less (Scaling unsupervised learning).
- Sets unsupervised learning and reasoning as two complementary paradigms, with GPT-4.5 an example of scaling unsupervised learning by scaling up compute and data along with architecture and optimization innovations, trained on Microsoft Azure AI supercomputers (Scaling unsupervised learning).
- Says that for GPT-4.5 OpenAI developed new, scalable techniques that enable training larger and more powerful models with data derived from smaller models, improving its steerability, understanding of nuance and natural conversation, and reports win-rates for GPT-4.5 over GPT-4o in comparative evaluations with human testers — 56.8% on creative intelligence queries, 63.2% on professional queries and 57.0% on everyday queries, the category names as the page's chart data gives them (Training for human collaboration).
- Says that GPT-4.5 does not think before it responds, which distinguishes it from reasoning models like OpenAI o1, and that it is a more general-purpose model than o1 and o3-mini (Stronger reasoning on the horizon).
- Says that GPT-4.5 was trained with new techniques for supervision combined with traditional supervised fine-tuning and reinforcement learning from human feedback methods like those used for GPT-4o (Safety).
- Says that in ChatGPT GPT-4.5 has access to the latest up-to-date information with search, supports file and image uploads and canvas, but does not support Voice Mode, video and screensharing; and that in the API it supports function calling, Structured Outputs, streaming and system messages, and vision capabilities through image inputs (How to use GPT-4.5 in ChatGPT; How to use GPT-4.5 in the API).
- Reports benchmark results for GPT-4.5 against GPT-4o and o3-mini (high): 71.4% on GPQA, 36.7% on AIME '24, 85.1% on MMMLU, 74.4% on MMMU, 32.6% on SWE-Lancer Diamond and 38.0% on SWE-Bench Verified (Appendix).

## Limits

- It is an announcement and not a technical report: it states no parameter count, no architecture beyond "architecture and optimization innovations", no model context length, no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format.
- The page now carries a notice at its head that the launch post is outdated and points to the current frontier models; the notice was not on the page at publication (the Wayback capture of 1 March 2025 has no such notice), and the availability information reflects the February 2025 launch.
- The benchmark numbers are OpenAI's own, and the footnote records that the SWE-Lancer and SWE-Bench numbers are best internal performance.
- It says that OpenAI was evaluating whether to continue serving GPT-4.5 in the API long-term, because it is more expensive than and not a replacement for GPT-4o.
