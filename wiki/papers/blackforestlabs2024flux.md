---
type: paper
title: "FLUX.1 [dev] Model Card"
authors: [Black Forest Labs]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/black-forest-labs/FLUX.1-dev"
aliases: ["FLUX.1 dev model card"]
summary: "The model card of FLUX.1 [dev]: a 12-billion-parameter rectified flow transformer that generates images from text, trained using guidance distillation, with its open weights released under the FLUX.1 [dev] Non-Commercial License."
review: draft
---

The model card is published by Black Forest Labs on its own Hugging Face repository and is not on arXiv; the repository is gated behind a licence acceptance, and the passages quoted in the wiki were copied from the rendered card, whose December 2024 snapshot the [Wayback Machine](https://web.archive.org/web/20241230142818/https://huggingface.co/black-forest-labs/FLUX.1-dev) holds. The tool does not read a gated repository, so `dlt verify` cannot compare its quotes with the card.

## What it shows

- Says that FLUX.1 [dev] is a 12 billion parameter rectified flow transformer capable of generating images from text descriptions, and links the blog post that announces it.
- Says that its output quality is cutting-edge and second only to FLUX.1 [pro], that its prompt following matches closed-source alternatives, and that it is trained using guidance distillation, which makes it more efficient.
- Says that the weights are open, for scientific research and for artists' workflows, and that generated outputs can be used for personal, scientific and commercial purposes as described in the FLUX.1 [dev] Non-Commercial License.
- Says that Black Forest Labs provides a reference implementation of FLUX.1 [dev], as well as sampling code, in a dedicated GitHub repository, and encourages developers and creatives to use it as a starting point.
- The repository record dates the creation of the repository to 31 July 2024 and tags the model `text-to-image` with English language and the licence `flux-1-dev-non-commercial-license`.

## Limits

The card is a model card, not a technical report: it names no architecture beyond "rectified flow transformer" and 12 billion parameters, no layer or head counts, no vocabulary, no context length, and no training data, optimizer, schedule, batch size or precision. The blog post it links gives the release and the distillation from FLUX.1 [pro], and the reference implementation gives the numbers of the architecture, as the [[FLUX.1 dev]] entry records.
