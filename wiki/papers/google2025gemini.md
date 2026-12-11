---
type: paper
title: "Gemini 3 Pro Model Card"
authors: [Google DeepMind]
year: 2025
venue: "Google DeepMind model card"
url: https://storage.googleapis.com/deepmind-media/Model-Cards/Gemini-3-Pro-Model-Card.pdf
aliases: ["Gemini 3 Pro Model Card"]
summary: "Google DeepMind's model card for Gemini 3 Pro, which describes the model's architecture, its training data and hardware, its intended use, and its safety and frontier-safety evaluations."
review: draft
---

The card is published by Google DeepMind on its own site and is not on arXiv; its landing page is https://deepmind.google/models/model-cards/gemini-3-pro, which serves the PDF whose address is in `url`. The copy read here is the version updated in May 2026, which records the model's release as November 2025. The tool does not read a PDF, so the passage quoted in the wiki was copied from the PDF by hand.

## What it shows

- Describes Gemini 3 Pro as the next generation in the Gemini series, "a suite of highly-capable, natively multimodal, reasoning models", with a Deep Think mode that is an optional setting at inference time (Model Information, Description).
- Gives the release as November 2025 and the knowledge cutoff as January 2025 (Model Information; Intended Usage and Limitations).
- Gives the inputs as text, images, audio and video, with a token context window of up to 1M, and the output as text of up to 64K tokens (Model Information, Inputs and Outputs).
- Calls the model a sparse mixture-of-experts, transformer-based model with native multimodal support for text, vision and audio inputs, and says that sparse MoE models activate a subset of the parameters per token by routing tokens to a subset of experts (Architecture).
- Says that the pre-training dataset included publicly available web documents, text, code, images, audio and video, and that the post-training dataset included instruction-tuning, reinforcement-learning and human-preference data, with reinforcement learning over multi-step reasoning, problem-solving and theorem-proving data (Model Data, Training Dataset).
- Says that it was trained on Google's Tensor Processing Units with JAX and ML Pathways (Implementation and Sustainability).
- Reports the intended uses and limitations, the safety evaluations and the mitigations, including dataset filtering, conditional pre-training, supervised fine-tuning and reinforcement learning from human and critic feedback (Intended Usage and Limitations; Ethics and Content Safety).
- Finds that the model reached no critical capability level of Google DeepMind's Frontier Safety Framework of September 2025 in the CBRN, cybersecurity, harmful manipulation, machine-learning R&D and misalignment domains (Frontier Safety).

## Limits

The card is a model card, not a technical report: it states no parameter count, layer count, width, head count, feed-forward width, vocabulary, number of experts, number of training tokens, optimizer, learning-rate schedule, batch size or number format, and it publishes no configuration file and no weights. It names no attention mechanism, positional encoding or routing rule beyond calling the model a sparse mixture-of-experts transformer. Its evaluation section reports scores on a set of benchmarks, and the card says that additional benchmarks and the details of its approach, results and methodologies are on a separate page. The card says that it is updated from time to time and that its automated safety evaluations are not directly comparable with those in earlier Gemini model cards.
