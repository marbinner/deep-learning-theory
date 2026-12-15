---
type: paper
title: "Claude Fable 5 and Claude Mythos 5"
authors: [Anthropic]
year: 2026
venue: "Anthropic"
url: "https://www.anthropic.com/news/claude-fable-5-mythos-5"
aliases: ["Fable launch announcement", "Anthropic 2026b"]
summary: "Anthropic's announcement of 9 June 2026 releasing Claude Fable 5 and Claude Mythos 5: the vision and coding results, the new safeguards and their classifiers, the pricing, and availability."
review: draft
---

The announcement is published on Anthropic's site on 9 June 2026 and is not on arXiv; the page is readable by the tool, so the passages quoted in the wiki were copied from it. The title of this note names the paper it cites; the model it announces has a page of its own, [[Claude Fable 5]].

## What it shows

- Announces the release of Claude Fable 5 on 9 June 2026 as a Mythos-class model made safe for general use, with capabilities that exceed those of any model Anthropic has made generally available, and Claude Mythos 5, the same underlying model with the cybersecurity safeguards lifted, deployed through Project Glasswing with the US government for vetted cyberdefenders and infrastructure providers.
- Reports state-of-the-art results in software engineering, knowledge work, vision, scientific research and other areas, including codebase-wide migration, vision-only play of Pokémon FireRed from raw screenshots, and novel hypotheses in molecular biology from Mythos 5.
- Describes the new safeguards: classifiers that detect requests related to cybersecurity, biology and chemistry, or distillation, with the response automatically handled by Claude Opus 4.8 and users informed when this occurs; the classifiers trigger on average in less than 5% of sessions and more than 95% of Fable sessions involve no fallback at all.
- Reports that Fable 5 and Mythos 5 are offered at $10 per million input tokens and $50 per million output tokens, and describes availability on the Claude API, claude.ai and subscription plans, with Fable 5 removed from subscription plans on 23 June 2026 unless capacity allows an extension.
- Reports that in the automated alignment assessment Mythos 5's level of misaligned behavior was low and similar to that of Opus 4.8, and that Fable 5's level of alignment will be similar given that they are the same underlying model.

## Limits

The announcement is a product page, not a technical report: it states no parameter count, no architecture, no training data or tokens, no optimizer or schedule, and no context window. The benchmark and red-teaming figures are Anthropic's own or its partners', and the post was edited on 9 June 2026 to note that the AAV candidates in the gene-therapy example were developed by Dyno Therapeutics.