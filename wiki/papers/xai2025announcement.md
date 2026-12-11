---
type: paper
title: "Grok 4 announcement"
authors: [xAI]
year: 2025
venue: "xAI news"
url: "https://web.archive.org/web/20250711220811/https://x.ai/news/grok-4"
aliases: ["xAI 2025 Grok 4 announcement"]
summary: xAI's announcement of Grok 4 of July 9, 2025, describing reinforcement learning at pretraining scale on the Colossus cluster, native tool use, the Heavy variant with parallel test-time compute, and the API's 256k context window.
review: draft
---

## What it shows

- Announces Grok 4, with native tool use and real-time search integration, as the most intelligent model in the world, available to SuperGrok and Premium+ subscribers and through the xAI API, and a new SuperGrok Heavy tier with access to Grok 4 Heavy, the most powerful version of Grok 4 (opening paragraph).
- Says that Grok 4's reinforcement learning ran on Colossus, xAI's 200k GPU cluster, to refine Grok's reasoning abilities at a pretraining scale, made possible by innovations throughout the stack that increased the compute efficiency of the training by 6x and by a data-collection effort that significantly expanded the verifiable training data from primarily math and coding data to many more domains, with the training run on over an order of magnitude more compute than previously (Scaling Up Reinforcement Learning).
- Says that Grok 4 was trained with reinforcement learning to use tools, such as a code interpreter and web browsing, and to search X with keyword and semantic search tools and view media to improve the quality of its answers (Native Tool Use).
- Says that xAI made further progress on parallel test-time compute, which allows Grok to consider multiple hypotheses at once, in the model it calls Grok 4 Heavy, that it saturates most academic benchmarks and is the first model to score 50% on Humanity's Last Exam (Grok 4 Heavy).
- Reports that Grok 4 sets a new state of the art for closed models on ARC-AGI V2 with 15.9%, that Grok 4 Heavy leads USAMO'25 with 61.9%, and that Grok 4 Heavy is the first to score 50.7% on Humanity's Last Exam, text-only subset (Frontier Intelligence).
- Says that the Grok 4 API gives developers frontier multimodal understanding, a 256k context window, advanced reasoning capabilities to tackle complex tasks across text and vision, and real-time data search across X, the web and news sources via the live search API (Grok 4 API).
- Describes an upgraded Voice Mode in which Grok can see what the user sees through the camera, and announces plans to expand reinforcement learning beyond verifiable rewards in controlled domains to complex real-world problems, and to keep improving multimodal capabilities, integrating vision, audio and beyond (Grok 4 Voice Mode; What's Next).

## Limits

- This is an announcement post, not a technical report: it gives no parameter count, architecture, layer and head counts, vocabulary size, pretraining-token count, optimizer, schedule, batch size or precision, and it says nothing of the licence or the weights, which it does not publish.
- It names no training-data mix beyond the verifiable training data of math and coding expanded to many more domains, and it gives no context length beyond the 256k of the API.