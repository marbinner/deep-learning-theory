---
type: paper
title: "Gemini 2.0 Flash Model Card"
authors: [Google DeepMind]
year: 2025
venue: "Google DeepMind model card"
url: https://storage.googleapis.com/deepmind-media/Model-Cards/Gemini-2-0-Flash-Model-Card.pdf
aliases: ["Gemini 2.0 Flash Model Card"]
summary: "Google DeepMind's model card for Gemini 2.0 Flash, which describes the model's inputs and outputs, its sparse mixture-of-experts architecture, its training data and its safety evaluations."
review: draft
---

The card is published by Google DeepMind on its own site and is not on arXiv; its address is in `url`. The copy read here is the card published on 15 April 2025, which describes the generally available Gemini 2.0 Flash. The tool does not read a PDF, so the passage quoted in the wiki was copied from the PDF by hand.

## What it shows

- Describes Gemini 2.0 Flash as a member of the Gemini 2.0 series, "a suite of highly-capable, natively multimodal models designed to power a new era of agentic systems", and says that it improves upon Gemini 1.5 Flash and offers enhanced quality at similar speeds (Model Information, Description).
- Gives the inputs as text strings, images, audio and video files with a 1,048,576-token context window, and the output as text with an 8,192-token output, with image outputs experimental as of the card's publication (Model Information, Inputs and Outputs).
- Says that the Gemini 2.0 series builds upon the sparse mixture-of-experts Transformer architecture used in Gemini 1.5, and that its enhancements include refined architectural design and novel optimization methods for training stability and computational efficiency (Model Information, Architecture).
- Gives the pretraining data as publicly available web documents, code in various programming languages, images, audio and video, and the post-training data as vetted instruction-tuning data with human-preference and tool-use data (Model Data, Training Dataset).
- Gives the knowledge cutoff as June 2024 and names hallucinations, causal understanding, complex logical deduction and counterfactual reasoning among the known limitations (Intended Usage and Limitations).
- Says that the model was trained on Google's Tensor Processing Units with JAX and ML Pathways (Implementation and Sustainability).
- Lists dataset filtering, conditional pre-training, supervised fine-tuning, reinforcement learning from human and critic feedback, safety policies and product-level safety filtering among the mitigations (Risks and Mitigations).
- Reports benchmark scores against Gemini 1.5 Flash and Gemini 1.5 Pro, including MMLU-Pro 77.6%, LiveCodeBench v5 34.5%, GPQA diamond 60.1%, SimpleQA 29.9%, MATH 90.9% and MRCR (1M) 70.5% for the generally available model (Evaluation).

## Limits

The card is a model card and not a technical report: it states no parameter count, number of activated parameters, depth, width, feed-forward width, head count, vocabulary, number of experts, number of training tokens, optimizer, learning-rate schedule, batch size or number format, and it publishes no configuration file and no weights. It names no attention mechanism, positional encoding, normalization, activation function or routing rule beyond calling the architecture a sparse mixture-of-experts Transformer. Its benchmark table is the developer's own evaluation and gives the scores without the evaluation harness. The card says that a detailed technical report accompanies it; this note rests on the card alone.
