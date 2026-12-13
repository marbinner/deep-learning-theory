---
type: paper
title: "Snowflake Arctic: The Best LLM for Enterprise AI — Efficiently Intelligent, Truly Open"
authors: [Snowflake AI Research]
year: 2024
venue: "Snowflake AI Research blog"
url: "https://www.snowflake.com/en/blog/arctic-open-efficient-foundation-language-models-snowflake/"
summary: Snowflake's announcement of Arctic, a dense-and-mixture-of-experts hybrid language model of 480 billion parameters, with its training curriculum and its release under the Apache 2.0 licence.
review: draft
---

## What it shows

- Arctic is a "Dense-MoE Hybrid transformer architecture" that combines a 10B dense transformer model with a residual 128x3.66B MoE MLP, resulting in 480B total and 17B active parameters chosen with a top-2 gating (Training efficiency).
- The model has 480B parameters spread across 128 fine-grained experts, and top-2 gating chooses the 17B active parameters; the report contrasts this with mixture-of-experts models built with fewer experts (Training efficiency, first insight).
- It was trained with a three-stage data curriculum whose stages have 1T, 1.5T and 1T tokens: generic skills in the first stage and enterprise-focused skills in the latter two (Training efficiency, third insight).
- It is trained with a 4K attention context window, and Snowflake reports that it is developing a sliding-window implementation and looks forward to extending to a 32K attention window with the community (Open source serving code).
- The base and instruct checkpoints are released under the Apache 2.0 licence with ungated access to weights and code (Truly open; Open source serving code).
- Arctic was released on 24 April 2024, and Snowflake describes it as an auto-regressive mixture-of-experts model (page date; Inference efficiency).
- The announcement reports benchmark scores on coding (HumanEval+ and MBPP+), SQL generation (Spider), instruction following (IFEval), world knowledge and reasoning, and a training budget of under 3K GPU weeks (Top-tier enterprise intelligence; Metrics).

## Limits

- The post is a release announcement and not a technical report: it gives the parameter counts, the number of experts, the top-2 gating and the token counts of the three curriculum stages, but no number of layers, hidden size, feed-forward width, head counts, vocabulary or context length beyond the 4K attention window.
- It gives no optimizer, learning-rate schedule, batch size or training precision, no description of the normalization layers, the position encoding or the residual connection, and no method or data for the instruction-tuned checkpoint.
- The 480B and 17B counts are rounded in the post; it does not give the exact number of parameters of either released checkpoint.
