---
type: paper
title: "Cheaper, Better, Faster, Stronger"
authors: [Mistral team]
year: 2024
venue: "Mistral AI blog"
url: "https://mistral.ai/news/mixtral-8x22b/"
summary: "The announcement of Mixtral 8x22B of April 2024: a sparse mixture-of-experts model that uses 39B active parameters out of 141B, released under Apache 2.0 with a 64K-token context window and fluent in five languages."
review: draft
---

## What it shows

- Mixtral 8x22B is Mistral AI's open sparse mixture-of-experts model: it uses only 39B active parameters out of 141B (opening paragraphs).
- The weights are released under Apache 2.0, "the most permissive open-source licence, allowing anyone to use the model anywhere without restrictions" ("Truly open").
- The model's context window is 64K tokens, which "allows precise information recall from large documents" (strengths list).
- Mixtral 8x22B is fluent in English, French, Italian, German and Spanish, has strong mathematics and coding capabilities, and is natively capable of function calling (strengths list).
- Mixtral 8x22B "is a natural continuation of our open model family"; its sparse activation patterns make it faster than any dense 70B model (Efficiency at its finest).
- The instructed version of Mixtral 8x22B, which the announcement says is released the day of the post, scores 90.8% on GSM8K maj@8 and 44.6% on Math maj@4 (Maths & Coding).

## Limits

- The post is an announcement, not a technical report: it gives no architecture numbers beyond the two parameter counts and the context window, and no training details.
- It does not state the layer count, the widths, the head counts, the number of experts per layer or the precision of the weights; those are read from the model's configuration file.
- The 8x22B has no technical report; the Mixtral of Experts paper [[jiang2024mixtral]] describes the 8x7B variant only.
