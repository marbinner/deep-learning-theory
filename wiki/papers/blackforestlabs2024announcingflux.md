---
type: paper
title: "Announcing Black Forest Labs"
authors: [Black Forest Labs]
year: 2024
venue: "Black Forest Labs blog"
url: "https://blackforestlabs.ai/announcing-black-forest-labs/"
aliases: ["FLUX.1 announcement", "Black Forest Labs announcement"]
summary: "Black Forest Labs' announcement of 1 August 2024 of the FLUX.1 suite: FLUX.1 [pro], the open-weight guidance-distilled FLUX.1 [dev], and FLUX.1 [schnell], 12B-parameter diffusion transformers built on flow matching."
review: draft
---

The announcement is a post on Black Forest Labs' blog, dated 1 August 2024, and is not on arXiv. The tool does not read this site, so `dlt verify` cannot compare its quotes with the post; they were copied from the rendered page.

## What it shows

- Announces the launch of Black Forest Labs and the FLUX.1 suite: FLUX.1 [pro], the best model, available through the API; FLUX.1 [dev], the open-weight guidance-distilled model for non-commercial applications; and FLUX.1 [schnell], the fastest model for local development and personal use (opening section).
- Says FLUX.1 [dev] is an open-weight, guidance-distilled model for non-commercial applications, directly distilled from FLUX.1 [pro], and obtains similar quality and prompt adherence capabilities while being more efficient than a standard model of the same size (the FLUX.1 [dev] section).
- Says all public FLUX.1 models are based on a hybrid architecture of multimodal and parallel diffusion transformer blocks, scaled to 12B parameters, built on flow matching, with rotary positional embeddings and parallel attention layers (the transformer section).
- Says a more detailed tech report would be published in the near future (the transformer section).

## Limits

The post is an announcement, not a technical report: it gives no layer or head counts, no width, no vocabulary, no context length, and no training data, optimizer, schedule, batch size or precision, and it names no dataset or benchmark beyond its own comparison of the suite.
