---
type: paper
title: "DBRX Base model card"
authors: [Databricks]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/databricks/dbrx-base"
summary: The model card of DBRX Base, with its licence, its text-only input and output, its context length and the pointer to the technical report.
review: draft
---

## What it shows

- DBRX Base is the pretrained mixture-of-experts language model trained from scratch by Databricks, and DBRX Instruct is the fine-tuned version for few-turn interactions; both are released under the Databricks Open Model License (Model Overview).
- The model accepts text-based inputs and produces text-based outputs, with a context length of up to 32,768 tokens (Model Overview).
- The card gives the licence as the Databricks Open Model License, version 1.0, with the Databricks Open Model Acceptable Use Policy, and names Databricks, Inc. as the owner (Model Overview).
- The card states that DBRX has 132 billion parameters in all and 36 billion active on any input, is pretrained on 12 trillion tokens of text and code, has 16 experts of which it chooses 4, and uses rotary position encodings, gated linear units, grouped-query attention and the GPT-4 tokenizer (Model Overview).
- The card directs the reader to the technical blog post for the full details of the DBRX models (opening section; Model Overview).
- The repository is gated: the card says that one requests access to the repository before downloading the weights (Quickstart Guide).

## Limits

- The card is the model card of the released weights and not a technical report: it repeats the summary of the report and gives no number of layers, width, feed-forward width, head counts or vocabulary.
- It gives no release date, repeats the report's 12 trillion training tokens, and gives no optimizer, schedule, batch size or training precision, and no description of the normalization layers or the residual connection.
- The card of DBRX Base describes the chat variant only by name; the post-training of DBRX Instruct is not its subject.
