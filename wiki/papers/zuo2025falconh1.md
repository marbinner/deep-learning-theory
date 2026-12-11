---
type: paper
title: "Falcon-H1: A Family of Hybrid-Head Language Models Redefining Efficiency and Performance"
authors: [Jingwei Zuo, Maksim Velikanov, Ilyas Chahed, Younes Belkada, Dhia Eddine Rhayem, Guillaume Kunsch, Hakim Hacid, Hamza Yous, Brahim Farhat, Ibrahim Khadraoui, Mugariya Farooq, Giulia Campesan, Ruxandra Cojocaru, Yasser Djilali, Shi Hu, Iheb Chaabane, Puneesh Khanna, Mohamed El Amine Seddik, Ngoc Dung Huynh, Phuc Le Khac, Leen AlQadi, Billel Mokeddem, Mohamed Chami, Abdalgader Abubaker, Mikhail Lubinets, Kacper Piskorski, Slim Frikha]
year: 2025
venue: "arXiv preprint"
arxiv: "2507.22448"
summary: The technical report of Falcon-H1, a family of hybrid-head language models that run attention and Mamba-2 state-space layers in parallel in every block, from 0.5B to 34B parameters, with their data strategy, training and post-training.
review: draft
---

## What it shows

- Falcon-H1 is a family of language models with a parallel hybrid architecture: every block holds one attention layer and one Mamba-2 state-space layer side by side, instead of alternating them over depth. The model card of the released weights calls them causal decoder-only models.
- The family spans 0.5B, 1.5B, 1.5B-deep, 3B, 7B and 34B parameters, in base and instruction-tuned variants, with quantized instruction-tuned models as well.
- Pretraining data is drawn from web crawls (FineWeb for English, Common Crawl for the other 17 languages), code, math and in-house rewritten and synthetic data; the corpus is expanded to more than 20T tokens, of which up to 18T are used for training.
- The report gives the 34B model a budget of about 18 trillion tokens in Table 1, and positions it against models up to 70B parameters with fewer parameters and less data.
- Post-training of the instruction-tuned variants is two stages: supervised fine-tuning, then direct preference optimization.

## Limits

- The report gives the architecture of the family as a whole and per-model numbers in tables; the released configuration files give the exact per-model values used for the catalogue entries.
