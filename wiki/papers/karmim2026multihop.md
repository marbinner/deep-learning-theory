---
type: paper
title: "Multi-Hop Knowledge Composition is Bound by Pretraining Exposure"
authors: [Yannis Karmim, Luis Martí, Djamé Seddah, Valentin Barriere]
year: 2026
venue: "Findings of the Association for Computational Linguistics: EMNLP 2026, pages 45815-45825"
arxiv: "2606.09338"
doi: 10.18653/2026.findings-emnlp.2144
summary: In a controlled biography setting, two-hop composition transfers to unseen questions of individuals exposed to compositional pretraining but never to those never exposed, under nine augmentation formats.
review: draft
---

## What it shows

- Extends the synthetic biography framework of Allen-Zhu and Li with friend and enemy relations to build a controlled natural-language multi-hop setting: 100k individuals, each with six attributes and one directional friend and one enemy relation, split into a population exposed to compositional pretraining contexts and a held-out population whose individuals never appear as intermediate entities in any compositional chain (Section 3).
- Confirms the compositionality gap in this controlled setting: under 1+2-hop finetuning with no augmentation, GPT-2 models at near-perfect 1-hop accuracy on the held-out population (0.93-0.94 at three sizes, 124M to 774M parameters) score near chance (0.01-0.02) on 2-hop queries, and LoRA fine-tuning does not close the gap, which the paper reads as a pretraining failure rather than a capacity limit (Section 4, Tables 4 and 5).
- Tests nine data-centric pretraining augmentation formats varying data format (natural language vs. RDF) and bridge verbalization (explicit vs. implicit): implicit augmentation in isolation reaches 2-hop accuracy 0.89-0.90 on unseen questions of exposed individuals where the explicit-only setups stay at chance 0.02, and mixing formats reaches 0.71-0.81 (Section 4, Table 2).
- Reports that 2-hop accuracy on the held-out population stays at chance (0.01-0.02) under every condition, including all nine augmentations, and that the finding replicates on a Llama-style architecture; the paper establishes that pretraining exposure to compositional contexts is a necessary condition for implicit multi-hop composition, and suggests that augmentation induces entity-specific associations rather than a reusable composition logic (Sections 4 and 5, Tables 2 and 3).

## Limits

The setting is fully synthetic and restricted to two relation types (friend, enemy); the paper says generalization to naturally occurring corpora is untested, and asks as an open question whether naturally co-occurring related facts in long-context corpora could substitute for explicit compositional supervision (Limitations). The augmentation experiments use a single atomic/compositional mixing ratio (30/70) per condition, which the paper argues is a conservative choice (Section B.5). The augmentation experiments use GPT-2 small to large; the paper argues scale would not change the central claim since the compositionality gap persists up to 175B parameters (Press et al., 2023), its own baseline confirms near-zero 2-hop accuracy from 124M to 774M, and the claim concerns exposure, not capacity. Alternative training objectives such as reinforcement learning and knowledge distillation are not evaluated.
