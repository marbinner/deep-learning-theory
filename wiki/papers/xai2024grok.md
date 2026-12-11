---
type: paper
title: "Open Release of Grok-1"
authors: [xAI]
year: 2024
venue: "xAI"
url: "https://x.ai/news/grok-os"
aliases: [Grok-1 open release announcement]
summary: "xAI's announcement of 17 March 2024 releasing the weights and architecture of Grok-1, a 314-billion-parameter Mixture-of-Experts language model trained from scratch by xAI, under the Apache 2.0 license."
review: draft
---

The announcement is published by xAI on its own site and is not on arXiv. It describes the released checkpoint: the base model of Grok-1, trained from scratch on a large amount of text data, with 25% of the weights active on a given token, released under the Apache 2.0 license on 17 March 2024.

## What it shows

- Grok-1 is a 314-billion-parameter Mixture-of-Experts model trained from scratch by xAI, and the release is the raw base model checkpoint from the pre-training phase, which concluded in October 2023, not fine-tuned for any specific application.
- 25% of the weights are active on a given token.
- The weights and the architecture are released under the Apache 2.0 license, with the code at the address the announcement links, github.com/xai-org/grok (which redirects to github.com/xai-org/grok-1).

## Limits

- The announcement gives no architectural numbers beyond the parameter count and the expert share: no number of layers, widths, heads, vocabulary, context length, training tokens, optimizer, schedule, batch size or precision. Those are read from the model specifications in the repository README and the code, which the entry cites alongside it.
