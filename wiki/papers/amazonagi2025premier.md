---
type: paper
title: "Amazon Nova Premier: Technical Report and Model Card"
authors: [Amazon Artificial General Intelligence]
year: 2025
venue: "Amazon Technical Reports"
url: "https://www.amazon.science/publications/amazon-nova-premier-technical-report-and-model-card"
aliases: ["Amazon Nova Premier technical report", "Nova Premier technical report"]
summary: "Amazon's technical report and model card for Nova Premier of 30 April 2025: its most capable multimodal understanding model and teacher for distillation, with its benchmark, runtime and responsible-AI evaluations."
review: draft
---

The report was published on Amazon Science on 30 April 2025 as an addendum to "The Amazon Nova Family of Models: Technical Report and Model Card" ([[amazonagi2024nova]]), as the report itself states, and is not on arXiv. Its page gives the author as "Amazon Artificial General Intelligence" and the journal as Amazon Technical Reports; the BibTeX its page offers gives the same. The tool does not read this site, so `dlt verify` cannot compare its quotes with the report; they were copied from the report's PDF as its page shows it.

## What it shows

- The Abstract says that Nova Premier is Amazon's most capable multimodal foundation model and teacher for model distillation, that it processes text, images and videos with a one-million token context window enabling the analysis of large codebases, long documents and long videos in a single prompt, and that it enables customers to use Amazon Bedrock to create customized variants of Nova Pro, Nova Lite and Nova Micro.
- Section 1 says that Nova Premier is the most capable multimodal understanding model for complex tasks and teacher for model distillation, that its context length of one million tokens enables the analysis of large codebases, documents longer than 400 pages or 90-minute-long videos, and that it has been optimized for code generation, retrieval-augmented generation, video understanding, document understanding, function calling and agentic interactions.
- Section 2.1 reports benchmark results on text-only, multimodal and agentic benchmarks against Nova Pro, Claude-3.5 Sonnet-v2, Claude-3.7 Sonnet and GPT-4.5; Section 2.2 reports Artificial Analysis runtime figures.
- Section 3 reports the responsible-AI development and evaluations, following the approach of the family report, and the evaluations of the Frontier Model Safety Framework's three risk domains.

## Limits

The report gives no parameter count, no architectural numbers, no vocabulary size, no number of pretraining tokens, no optimizer, schedule, batch size or precision, no description of the pretraining or post-training data or methods beyond saying that the RAI requirements were infused through data collection, pre-training, post-training and deployment, and no statement of what Nova Premier itself was distilled from or post-trained with. It publishes no weights, no licence and no configuration file.
