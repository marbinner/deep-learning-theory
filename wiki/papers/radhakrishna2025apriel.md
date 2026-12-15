---
type: paper
title: "Apriel-1.5-15b-Thinker."
authors: [Shruthan Radhakrishna, Aman Tiwari, Aanjaneya Shukla, Masoud Hashemi, Rishabh Maheshwary, Shiva Krishna Reddy Malay, Jash Mehta, Pulkit Pattnaik, Saloni Mittal, Khalil Slimi, Kelechi Ogueji, Akintunde Oladipo, Soham Parikh, Oluwanifemi Bamgbose, Toby Liang, Ahmed Masry, Khyati Mahajan, Sai Rajeswar Mudumba, Vikas Yadav, Sathwik Tejaswi Madhusudhan, Torsten Scholak, Sagar Davasam, Srinivas Sunkara, Nicholas Chapados]
year: 2025
venue: arXiv preprint
arxiv: "2510.01141"
doi:
summary: The technical report of ServiceNow's multimodal reasoning model Apriel-1.5-15B-Thinker, built from Pixtral-12B-Base-2409 by depth upscaling, staged continual pre-training and text-only fine-tuning without reinforcement learning.
review: draft
---

The arXiv record (2510.01141) and the authors' own BibTeX give the title as "Apriel-1.5-15b-Thinker"; the first page of the paper carries the heading "Apriel-1.5-15B-Thinker: Mid-training is all you need", which the arXiv title field does not. This note keeps the arXiv title, as the vault's paper notes do, and the heading is quoted here so a reader can find the paper under either.

## What it shows

- Presents Apriel-1.5-15B-Thinker, a 15-billion-parameter open-weights multimodal reasoning model from ServiceNow's SLAM Lab, built from Pixtral-12B-Base-2409 through three stages: depth upscaling of the decoder from 40 to 48 hidden layers with realignment of the projection network, a two-stage multimodal continual pre-training, and high-quality text-only supervised fine-tuning, with no reinforcement learning or preference optimization (Abstract, Sections 2-4).
- Reports that the model reaches 52 on the Artificial Analysis Intelligence Index, matching DeepSeek-R1-0528, and that across ten image benchmarks its performance is on average within five points of Gemini-2.5-Flash and Claude Sonnet-3.7 (Abstract); Table 3 gives 51.57 for the model and 52.01 for DeepSeekR1 0528, and Table 4 an average of 64.70 against 69.84 (Gemini 2.5 Flash) and 69.27 (Claude Sonnet 3.7), so the image gaps are 5.14 and 4.57 points.
- Releases the checkpoint, training recipes and evaluation protocols under the MIT license (Abstract).

## Limits

- The report is a training and evaluation report of one model; it gives no architecture derivation, no ablation of the depth-upscaling stage and no retraining from scratch to compare it with. Its one stage-against-stage comparison is between the two CPT stages (Table 1).
- The vision-benchmark scores come from VLMEvalKit and the text scores from Artificial Analysis, except for one self-reported row of Table 3, whose Apriel numbers were measured internally; they differ from Artificial Analysis' own on AA-LCR, τ²-Bench, AIME2025 and TerminalBench, where the judging models and the conditions differ (Section 6.1).
- The report states that safety mitigations were included but not pursued to the same depth (Section 4).