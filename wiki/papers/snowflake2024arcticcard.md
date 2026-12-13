---
type: paper
title: "Snowflake Arctic Instruct model card"
authors: [Snowflake]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/Snowflake/snowflake-arctic-instruct"
summary: The model card of Snowflake Arctic Instruct, with its developer, its Apache 2.0 licence, its release date and the summary of its dense-and-mixture-of-experts architecture.
review: draft
---

## What it shows

- Arctic is a dense-MoE hybrid transformer architecture pretrained from scratch by the Snowflake AI Research Team, and checkpoints of both the base and the instruct-tuned versions are released under the Apache 2.0 licence (Model Details).
- The developers are the Snowflake AI Research Team; the model takes text as input and generates text and code; the release date is 24 April 2024 (Model Details).
- Arctic combines a 10B dense transformer model with a residual 128x3.66B MoE MLP, resulting in 480B total and 17B active parameters chosen with a top-2 gating (Model Architecture).
- The card points to Snowflake's series of cookbooks for the architecture, the training process and the data, to Snowflake's blog for more information and links to those cookbooks, and to the repository's GitHub page for the latest details (Model Details; Model Architecture).
- The card gives the repository of the base checkpoint and that of the instruct checkpoint, and states that the model is run through Transformers' custom-code feature (Model Details; Usage).

## Limits

- The card is the model card of the released weights and not a technical report: it repeats the architecture summary of the blog and gives no number of layers, width, feed-forward width, head counts, vocabulary or context length.
- It gives no optimizer, learning-rate schedule, batch size or training precision, and no description of the normalization layers, the position encoding or the residual connection.
- It does not say how the instruct checkpoint was trained from the base checkpoint; it describes the two as released checkpoints and names no fine-tuning method or data.
- The 480B and 17B counts are rounded, and the card gives no exact parameter count.
