---
type: paper
title: "SynthCLIP: Are We Ready for a Fully Synthetic CLIP Training?"
authors:
  - "Hasan Abed Al Kader Hammoud"
  - "Hani Itani"
  - "Fabio Pizzati"
  - "Philip Torr"
  - "Adel Bibi"
  - "Bernard Ghanem"
year: 2024
venue: "arXiv preprint arXiv:2402.01832"
arxiv: "2402.01832"
doi: "10.48550/arXiv.2402.01832"
summary: "Trains CLIP on entirely synthetic text-image pairs generated at scale with text-to-image networks and LLMs, releases the SynthCI-30M dataset of 30 million captioned images with its code and models, and analyses the resulting CLIP models."
review: draft
---

## What it shows

- SynthCLIP, a CLIP model trained on entirely synthetic text-image pairs generated at scale with text-to-image networks and large language models with no human intervention, matches CLIP trained on CC12M on the aggregated metric at 30 million samples (a gain of 0.20% on the paper's multi-task metric) while still underperforming it in zero-shot evaluation (3.1% lower) (Abstract, Section 4.2); the paper analyses data generation strategy, number of samples required, scaling trends and the properties of the resulting models (Sections 3 to 4.3).
- SynthCI-30M is a purely synthetic dataset of 30 million captioned images, released with the code and the trained models as open source (Abstract).

## Limits

- The paper was under review as of its last revision (July 2024); no peer-reviewed venue is recorded on the arXiv page.