---
type: paper
title: "Code Llama model card"
authors: [Meta]
year: 2023
venue: "Hugging Face model card"
url: "https://huggingface.co/meta-llama/CodeLlama-34b-hf"
aliases: ["Code Llama model card"]
summary: The model card of the base Code Llama 34B release, with its licence, its text-only input and output, its training dates and its pointer to the technical report.
review: draft
---

## What it shows

- The repository holds the base 34B version of Code Llama, one of a collection of pretrained and fine-tuned generative text models from 7 billion to 34 billion parameters (the model card's opening section).
- The model is an autoregressive language model that uses an optimized transformer architecture, takes text only and generates text only (the section on model details).
- Meta trained Code Llama and its variants between January 2023 and July 2023; the card's licence section gives a custom commercial licence, while the page's metadata and the gated agreement name the Llama 2 Community License (the sections on model dates and licence).
- The card points to the technical report *Code Llama: Open Foundation Models for Code* (arXiv 2308.12950) for the data, the training and the evaluations (the section on the research paper and the section on training data).

## Limits

- The card gives the parameter count only as 34B and does not tabulate the layers, widths, heads or vocabulary; those are read from the configuration file of the release.
- It gives no optimizer, learning-rate schedule, batch size or training precision.
- It gives the licence as a custom commercial licence and as the Llama 2 Community License, without stating its terms.
