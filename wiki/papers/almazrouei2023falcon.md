---
type: paper
title: "The Falcon Series of Open Language Models"
authors: [Ebtesam Almazrouei, Hamza Alobeidli, Abdulaziz Alshamsi, Alessandro Cappelli, Ruxandra Cojocaru, Mérouane Debbah, Etienne Goffinet, Daniel Hesslow, Julien Launay, Quentin Malartic, Daniele Mazzotta, Badreddine Noune, Baptiste Pannier, Guilherme Penedo]
year: 2023
venue: "arXiv preprint"
arxiv: "2311.16867"
summary: The technical report of the Falcon series of causal decoder-only language models, 7B, 40B and 180B parameters, with the data, the architecture and the hyperparameters of their pretraining.
review: draft
---

## What it shows

- The Falcon series is three causal decoder-only language models of 7, 40 and 180 billion parameters, pretrained on 1,500, 1,000 and 3,500 billion tokens and released with open weights, the first two under the Apache 2.0 license.
- The pretraining corpus is predominantly RefinedWeb, a filtered and deduplicated web crawl, with small fractions of books, conversations, code and technical text, and no source is upsampled; the same mixture in percentage is used for the three models.
- The architecture follows PaLM with four changes: multigroup attention, a multiquery scheme with one key and value head per tensor-parallel degree; rotary position embeddings; GELU rather than a gated linear unit; and parallel attention and feed-forward blocks with biases removed from the linear layers.
- Falcon-40B has 60 blocks of width 8,192, 128 query heads and 8 key and value heads of dimension 64, a vocabulary of 65,024 tokens and a sequence length of 2,048; it was trained on 384 A100 40GB GPUs with a batch size of 1,152, a learning rate of 1.85e-4, a warm-up over 4 billion tokens and a cosine decay.
- The ablations behind these decisions were run at 1B and 3B parameters, and the report validates the data and architecture at 1B and 7B parameters.

## Limits

- The report's ablations are at 1B and 3B parameters, an order of magnitude below the compute of the models it describes, and its evaluations are zero-shot on a limited set of natural language tasks (Section 7.1).
- The report documents pretraining; it says that instruction-tuned and chat versions are made available to demonstrate possibilities, and leaves their post-training to future work.
- The report gives the architecture and hyperparameters in Table 16 and the data mixture in Table 15, not per-layer or per-tensor details; the released configuration files and weights are the record of the exact numbers.
